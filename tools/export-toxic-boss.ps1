param(
    [Parameter(Mandatory)][string]$JavaExe,
    [Parameter(Mandatory)][string]$FfdecJar,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'toxic-boss-work')
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$WorkDirectory = [IO.Path]::GetFullPath($WorkDirectory)
New-Item -ItemType Directory -Force $WorkDirectory | Out-Null
function Invoke-Ffdec([string[]]$Arguments, [string]$Log) {
    & $JavaExe -Xmx4g '-Djava.awt.headless=true' -jar $FfdecJar @Arguments *> "$WorkDirectory\$Log.log"
    if ($LASTEXITCODE -ne 0) { throw "FFDec failed: $WorkDirectory\$Log.log" }
}
if (-not (Test-Path "$WorkDirectory\source.xml")) {
    Invoke-Ffdec @('-swf2xml', "$repo\games\toxic2.swf", "$WorkDirectory\source.xml") 'xml'
}
[xml]$xml = Get-Content "$WorkDirectory\source.xml" -Raw
$tags = $xml.swf.tags
$sprites = @{}
foreach ($tag in $tags.item) {
    if ($tag.type -eq 'DefineSpriteTag') { $sprites[[int]$tag.spriteId] = $tag }
}
$stops = @{}
$callbacks = @{}
foreach ($id in (@(546,547,548) + @(616..638))) {
    $directory = Get-ChildItem "$repo\decomps\toxic2\scripts" -Directory -Filter "DefineSprite_${id}*" | Where-Object Name -Match "^DefineSprite_${id}(_|$)" | Select-Object -First 1
    if (-not $directory) { continue }
    foreach ($file in Get-ChildItem $directory.FullName -Recurse -Filter 'DoAction.as') {
        $frame = [int]($file.Directory.Name -replace '^frame_', '')
        $source = Get-Content $file.FullName -Raw
        if ($source -match '\bstop\(\)') { $stops[$id] = $frame }
        $callbacks["$id/$frame"] = $source
    }
}
$script:nextId = 30000
$displayCache = @{}
$snapshotCache = @{}
$synthetic = @{}
function Get-Display([int]$Id, [int]$Wanted) {
    $key = "$Id/$Wanted"
    if ($displayCache.ContainsKey($key)) { return ,$displayCache[$key] }
    $display = @{}; $birth = @{}; $frame = 1
    foreach ($tag in $sprites[$Id].subTags.item) {
        $depth = [int]$tag.depth
        if ($tag.type -like 'RemoveObject*') { $display.Remove($depth); $birth.Remove($depth) }
        if ($tag.type -like 'PlaceObject*') {
            if ($tag.placeFlagMove -ne 'true' -or -not $display.ContainsKey($depth)) {
                $display[$depth] = $tag.CloneNode($true); $birth[$depth] = $frame
            } else {
                $current = $display[$depth]
                foreach ($attribute in $tag.Attributes) {
                    if ($attribute.Name.StartsWith('placeFlag') -and $attribute.Value -eq 'false') { continue }
                    $current.SetAttribute($attribute.Name, $attribute.Value)
                }
                foreach ($child in $tag.ChildNodes) {
                    $old = $current.SelectSingleNode($child.Name)
                    if ($old) { [void]$current.RemoveChild($old) }
                    [void]$current.AppendChild($child.CloneNode($true))
                }
                if ($tag.placeFlagHasCharacter -eq 'true') { $birth[$depth] = $frame }
            }
            $display[$depth].SetAttribute('placeFlagMove', 'false')
        }
        if ($tag.type -eq 'ShowFrameTag') {
            if ($frame -eq $Wanted) { break }
            $frame++
        }
    }
    $result = @($display.Keys | Sort-Object | ForEach-Object { @{node=$display[$_]; birth=$birth[$_]} })
    $displayCache[$key] = $result
    return ,$result
}
function Get-ChildTime([int]$Id, [int]$Age, [int]$StateFrame) {
    if ($Id -eq 637) { return @($StateFrame, $Age, $true) }
    $count = [int]$sprites[$Id].frameCount
    $frame = if ($stops.ContainsKey($Id)) { [Math]::Min($Age + 1, $stops[$Id]) } else { 1 + $Age % $count }
    return @($frame, $Age, $false)
}
function Freeze([int]$Id, [int]$Frame, [int]$Age, [bool]$Held, [int]$StateFrame) {
    $key = "$Id/$Frame/$Age/$Held/$StateFrame"
    if ($snapshotCache.ContainsKey($key)) { return $snapshotCache[$key] }
    $idNew = $script:nextId++
    if ($idNew -ge 65535) { throw 'SWF character ID overflow' }
    $sprite = $xml.CreateElement('item')
    foreach ($pair in @{type='DefineSpriteTag'; spriteId="$idNew"; frameCount='1'; forceWriteAsLong='true'; hasEndTag='true'}.GetEnumerator()) {
        $sprite.SetAttribute($pair.Key, $pair.Value)
    }
    $sub = $xml.CreateElement('subTags'); [void]$sprite.AppendChild($sub)
    foreach ($entry in (Get-Display $Id $Frame)) {
        $node = $entry.node.CloneNode($true)
        $childId = [int]$node.characterId
        if ($sprites.ContainsKey($childId)) {
            $childAge = if ($Held) { $Age } else { [Math]::Max(0, $Age - ($entry.birth - 1)) }
            $time = Get-ChildTime $childId $childAge $StateFrame
            $replacement = Freeze $childId $time[0] $time[1] $time[2] $StateFrame
            $node.SetAttribute('characterId', "$replacement")
        }
        $clip = $node.SelectSingleNode('clipActions')
        if ($clip) { [void]$node.RemoveChild($clip); $node.SetAttribute('placeFlagHasClipActions', 'false') }
        [void]$sub.AppendChild($node)
    }
    foreach ($type in 'ShowFrameTag', 'EndTag') {
        $node = $xml.CreateElement('item'); $node.SetAttribute('type', $type); [void]$sub.AppendChild($node)
    }
    [void]$tags.InsertBefore($sprite, $tags.LastChild)
    $synthetic[$idNew] = $sprite
    $snapshotCache[$key] = $idNew
    return $idNew
}
function Get-Labels([int]$Id) {
    $labels = [ordered]@{}; $frame = 1
    foreach ($tag in $sprites[$Id].subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $labels[$tag.GetAttribute('name')] = $frame }
        if ($tag.type -eq 'ShowFrameTag') { $frame++ }
    }
    return $labels
}
function Get-Events([int]$Id, [int]$Frame, [int]$Age, [bool]$Held, [int]$StateFrame) {
    $key = "$Id/$Frame"
    # A stopped child does not re-execute its final frame script each tick.
    if (-not $Held -and $Age -eq $Frame - 1 -and $callbacks.ContainsKey($key)) {
        foreach ($match in [regex]::Matches($callbacks[$key], '\.([A-Za-z]+)\(\)')) {
            if ($match.Groups[1].Value -ne 'stop') { @{name=$match.Groups[1].Value; source_id=$Id; source_frame=$Frame} }
        }
    }
    foreach ($entry in (Get-Display $Id $Frame)) {
        $childId = [int]$entry.node.characterId
        if ($sprites.ContainsKey($childId)) {
            $childAge = if ($Held) { $Age } else { [Math]::Max(0, $Age - ($entry.birth - 1)) }
            $time = Get-ChildTime $childId $childAge $StateFrame
            Get-Events $childId $time[0] $time[1] $time[2] $StateFrame
        }
    }
}
$jobs = [Collections.Generic.List[object]]::new()
$states = Get-Labels 637
$roots = Get-Labels 638
function Add-State([string]$Name, [int]$RootFrame, [int]$StateFrame, [int]$Count, [bool]$Loop, [int]$RootId=638) {
    $ids = [Collections.Generic.List[int]]::new()
    $poses = [Collections.Generic.List[object]]::new()
    $events = [Collections.Generic.List[object]]::new()
    $debris = 0
    for ($age = 0; $age -lt $Count; $age++) {
        $ids.Add((Freeze $RootId $RootFrame $age $true $StateFrame))
        $body = @(0.0, 0.0)
        if ($Name -in 'stage1', 'jumpabout') {
            $timeline = if ($Name -eq 'stage1') { 618 } else { 630 }
            $outer = (Get-Display $timeline ($age + 1))[0].node.matrix
            $body = @(([double]$outer.translateX / 20), ([double]$outer.translateY / 20))
            if ($Name -eq 'jumpabout' -and $callbacks.ContainsKey("$timeline/$($age+1)")) {
                if ($callbacks["$timeline/$($age+1)"] -match 'debris_x_offset = (-?\d+)') { $debris = [int]$Matches[1] }
            }
        }
        $poses.Add(@{body=$body; debris_x_offset=$debris})
        foreach ($event in @(Get-Events $RootId $RootFrame $age $true $StateFrame)) {
            $event.frame = $age + 1; $events.Add($event)
        }
    }
    $jobs.Add(@{name="boss1_$Name"; ids=$ids.ToArray(); count=$Count; source_id=$RootId; root_frame=$RootFrame; state_frame=$StateFrame; loop=$Loop; poses=$poses.ToArray(); events=$events.ToArray()})
    Write-Host "Snapshot boss1_$Name ($Count frames)"
}
foreach ($name in 'start_left', 'start_right', 'wait', 'stage0_fall') { Add-State $name $roots.stage_0 0 1 $false }
Add-State 'stage1' $roots.stage_1 0 ([int]$sprites[618].frameCount) $true
foreach ($name in $states.Keys) {
    $child = (Get-Display 637 $states[$name] | Where-Object { $_.node.depth -eq '1' })[0].node
    $count = [int]$sprites[[int]$child.characterId].frameCount
    if ($name -eq 'jumpabout') { $count = 356 }
    Add-State $name $roots.stage_2 $states[$name] $count ($name -in 'walk_left', 'walk_right')
}
Add-State 'dead' $roots.dead 0 1 $false
$bulletLabels = Get-Labels 548
Add-State 'bullet_fire' $bulletLabels.normal 0 1 $true 548
Add-State 'bullet_finished' $bulletLabels.finished 0 ([int]$sprites[547].frameCount) $false 548
[IO.File]::WriteAllText("$WorkDirectory\boss.xml", $xml.OuterXml, [Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf', "$WorkDirectory\boss.xml", "$WorkDirectory\boss.swf") 'swf'
$ids = @($jobs | ForEach-Object ids | Sort-Object -Unique)
$selection = $ids -join ','
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $selection, '-format', 'sprite:png', '-export', 'sprite', "$WorkDirectory\png", "$WorkDirectory\boss.swf") 'png'
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $selection, '-format', 'sprite:svg', '-export', 'sprite', "$WorkDirectory\svg", "$WorkDirectory\boss.swf") 'svg'
$jobs.ToArray() | ConvertTo-Json -Depth 12 | Set-Content "$WorkDirectory\jobs.json" -Encoding utf8NoBOM
& (Join-Path $PSScriptRoot 'pack-toxic-boss.ps1') -WorkDirectory $WorkDirectory
