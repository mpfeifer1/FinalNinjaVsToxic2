param(
    [Parameter(Mandatory)][string]$JavaExe,
    [Parameter(Mandatory)][string]$FfdecJar,
    [switch]$EnvironmentOnly,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'toxic-visual-work')
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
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
$definitions = @{}
foreach ($tag in $tags.item) {
    if ($tag.type -eq 'DefineSpriteTag') { $sprites[[int]$tag.spriteId] = $tag }
    if ($tag.HasAttribute('characterID')) { $definitions[[int]$tag.characterID] = $tag }
}
$script:nextId = 30000
$script:displayCache = @{}
$script:snapshotCache = @{}
$script:textCache = @{}
$script:synthetic = @{}
$jobs = [Collections.Generic.List[object]]::new()
function New-Sprite($Display) {
    $id = $script:nextId++
    $sprite = $xml.CreateElement('item')
    foreach ($pair in @{type='DefineSpriteTag'; spriteId="$id"; frameCount='1'; forceWriteAsLong='true'; hasEndTag='true'}.GetEnumerator()) {
        $sprite.SetAttribute($pair.Key, $pair.Value)
    }
    $sub = $xml.CreateElement('subTags'); [void]$sprite.AppendChild($sub)
    foreach ($node in $Display) { [void]$sub.AppendChild($node.CloneNode($true)) }
    foreach ($type in 'ShowFrameTag','EndTag') {
        $node=$xml.CreateElement('item'); $node.SetAttribute('type',$type); [void]$sub.AppendChild($node)
    }
    [void]$tags.InsertBefore($sprite,$tags.LastChild)
    $script:synthetic[$id]=$sprite
    return $id
}
function Get-Display([int]$Id,[int]$Wanted) {
    $key="$Id/$Wanted"
    if ($script:displayCache.ContainsKey($key)) { return ,$script:displayCache[$key] }
    $display=@{}; $birth=@{}; $frame=1
    foreach ($tag in $sprites[$Id].subTags.item) {
        $depth=[int]$tag.depth
        if ($tag.type -like 'RemoveObject*') { $display.Remove($depth); $birth.Remove($depth) }
        if ($tag.type -like 'PlaceObject*') {
            if ($tag.placeFlagMove -ne 'true' -or -not $display.ContainsKey($depth)) {
                $display[$depth]=$tag.CloneNode($true); $birth[$depth]=$frame
            } else {
                $current=$display[$depth]
                foreach ($attribute in $tag.Attributes) {
                    if ($attribute.Name.StartsWith('placeFlag') -and $attribute.Value -eq 'false') { continue }
                    $current.SetAttribute($attribute.Name,$attribute.Value)
                }
                foreach ($child in $tag.ChildNodes) {
                    $old=$current.SelectSingleNode($child.Name)
                    if ($old) { [void]$current.RemoveChild($old) }
                    [void]$current.AppendChild($child.CloneNode($true))
                }
                if ($tag.placeFlagHasCharacter -eq 'true') { $birth[$depth]=$frame }
            }
            $display[$depth].SetAttribute('placeFlagMove','false')
        }
        if ($tag.type -eq 'ShowFrameTag') {
            if ($frame -eq $Wanted) { break }
            $frame++
        }
    }
    $result=@($display.Keys|Sort-Object|ForEach-Object{@{node=$display[$_];birth=$birth[$_]}})
    $script:displayCache[$key]=$result
    return ,$result
}
function Freeze([int]$Id,[int]$Frame,[int]$Age,[bool]$Held,$Values) {
    $key="$Id/$Frame/$Age/$Held/$($Values.health)/$($Values.ammo)/$($Values.cells)/$($Values.hide_text)/$($Values.text_only)"
    if ($script:snapshotCache.ContainsKey($key)) { return $script:snapshotCache[$key] }
    $display=[Collections.Generic.List[object]]::new()
    foreach ($entry in (Get-Display $Id $Frame)) {
        $node=$entry.node.CloneNode($true)
        $childId=[int]$node.characterId
        # FFDec treats a singular (zero-width) mask as unmasked. Flash instead
        # hides its contents, so snapshot the equivalent empty display region.
        if ($Id -in 1559,565 -and $Values.ContainsKey('health') -and [double]$Values.health -eq 0 -and [int]$node.depth -ge 2 -and [int]$node.depth -le 5) { continue }
        if ($Id -eq 2162 -and (($Values.hide_text -and $childId -eq 2161) -or ($Values.text_only -and $childId -ne 2161))) { continue }
        if ($node.GetAttribute('name') -eq 'health_mask' -and $Values.ContainsKey('health')) {
            $node.matrix.SetAttribute('hasScale','true')
            $node.matrix.SetAttribute('scaleX',([double]$Values.health / 4).ToString([cultureinfo]::InvariantCulture))
            if (-not $node.matrix.HasAttribute('scaleY')) { $node.matrix.SetAttribute('scaleY','1.0') }
        }
        if ($childId -in 446,2161) {
            $value=if($childId -eq 446){$Values.ammo}else{$Values.cells}
            $textKey="$childId/$value"
            if (-not $script:textCache.ContainsKey($textKey)) {
                $text=$definitions[$childId].CloneNode($true); $newId=$script:nextId++
                $text.SetAttribute('characterID',"$newId"); $text.SetAttribute('initialText',"$value")
                [void]$tags.InsertBefore($text,$tags.LastChild)
                $script:textCache[$textKey]=$newId
            }
            $node.SetAttribute('characterId',"$($script:textCache[$textKey])")
        } elseif ($sprites.ContainsKey($childId)) {
            $childAge=if($Held){$Age}else{[Math]::Max(0,$Age-($entry.birth-1))}
            $count=[int]$sprites[$childId].frameCount
            $stop=$count; $f=1; $hasStop=$false
            foreach ($tag in $sprites[$childId].subTags.item) {
                if ($tag.type -eq 'DoActionTag' -and $tag.actionBytes -eq '0700') { $stop=$f; $hasStop=$true; break }
                if ($tag.type -eq 'ShowFrameTag') { $f++ }
            }
            $childFrame=if($hasStop){[Math]::Min($childAge+1,$stop)}else{1+$childAge%[Math]::Max(1,$count)}
            $newId=Freeze $childId $childFrame $childAge $false $Values
            $node.SetAttribute('characterId',"$newId")
        }
        $clip=$node.SelectSingleNode('clipActions')
        if ($clip) { [void]$node.RemoveChild($clip); $node.SetAttribute('placeFlagHasClipActions','false') }
        $display.Add($node)
    }
    $newId=New-Sprite $display.ToArray()
    $script:snapshotCache[$key]=$newId
    return $newId
}
function Add-Animation([string]$Name,[int]$SourceId,[int]$Frame,[int]$Count,$Values=@{},[switch]$Loop) {
    $frames=[Collections.Generic.List[object]]::new()
    for($age=0;$age -lt $Count;$age++) {
        $sourceFrame=if($Loop){1+$age%[int]$sprites[$SourceId].frameCount}else{$Frame}
        $snapshot=Freeze $SourceId $sourceFrame $age (-not $Loop) $Values
        $frames.Add((Get-DisplaySynthetic $snapshot))
    }
    $id=New-Sprite @()
    $sprite=$script:synthetic[$id]
    $sprite.SetAttribute('frameCount',"$Count"); $sub=$sprite.subTags; $sub.RemoveAll()
    for($age=0;$age -lt $Count;$age++) {
        if($age -gt 0) {
            foreach($old in $frames[$age-1]) {
                $remove=$xml.CreateElement('item');$remove.SetAttribute('type','RemoveObject2Tag');$remove.SetAttribute('depth',"$($old.depth)");[void]$sub.AppendChild($remove)
            }
        }
        foreach($node in $frames[$age]){[void]$sub.AppendChild($node.CloneNode($true))}
        $show=$xml.CreateElement('item');$show.SetAttribute('type','ShowFrameTag');[void]$sub.AppendChild($show)
    }
    $end=$xml.CreateElement('item');$end.SetAttribute('type','EndTag');[void]$sub.AppendChild($end)
    $jobs.Add(@{name=$Name;id=$id;source_id=$SourceId;source_frame=$Frame;count=$Count;values=$Values})
    Write-Host "Snapshot $Name ($Count frames)"
}
function Get-DisplaySynthetic([int]$Id) {
    $sprite=$script:synthetic[$Id]
    return ,@($sprite.subTags.item|Where-Object{$_.type -like 'PlaceObject*'})
}
if($EnvironmentOnly) {
    $script:nextId=40000
    foreach($part in @(
        @('acid_surface_left',81,18),@('acid_surface_right',94,18),
        @('acid_flow_left',2610,6),@('acid_flow_right',2625,6),
        @('acid_splash',2227,20),@('acid_bubbles',168,268),
        @('acid_smoke',217,707)
    )) {
        Add-Animation $part[0] $part[1] 1 $part[2] @{} -Loop
    }
    Add-Animation 'acid_wall' 67 1 1
    Add-Animation 'acid_fill' 2634 1 1
} else {
Add-Animation 'spider_visual' 2205 1 31
Add-Animation 'gate_closed' 1471 1 1
Add-Animation 'gate_open' 1297 20 15
Add-Animation 'gate_close' 1297 10 15
Add-Animation 'spawner_normal' 471 1 1
Add-Animation 'spawner_collect' 471 10 34
foreach($entry in @(@('basic',929),@('platform',935),@('digger',932),@('walker',938))) {
    Add-Animation "pickup_$($entry[0])_normal" $entry[1] 1 19
    Add-Animation "pickup_$($entry[0])_collect" $entry[1] 10 35
}
foreach($health in 0..4) { Add-Animation "hud_health_$health" 1559 1 1 @{health=$health} }
Add-Animation 'hud_bomb_1_5' 453 1 1
foreach($entry in @(@(2,20),@(3,10),@(4,30))) {
    foreach($ammo in 1..5) { Add-Animation "hud_bomb_$($entry[0])_$ammo" 453 $entry[1] 1 @{ammo=$ammo} }
}
# The source uses a right-aligned embedded-font field; retain its exact glyph
# rasterization and alignment rather than replacing it with native text.
Add-Animation 'hud_cell_panel' 2162 1 1 @{hide_text=$true}
foreach($digit in 0..9) { Add-Animation "hud_digit_$digit" 2162 1 1 @{cells=$digit;text_only=$true} }
foreach($health in 0..9) { Add-Animation "hud_boss1_$health" 565 1 1 @{health=($health*0.111*4)} }
foreach($health in 0..5) { Add-Animation "hud_boss2_$health" 565 1 1 @{health=($health*0.2*4)} }
Add-Animation 'hud_pause_up' 1926 1 1
Add-Animation 'hud_pause_over' 1926 10 1
}
[IO.File]::WriteAllText("$WorkDirectory\visuals.xml",$xml.OuterXml,[Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf',"$WorkDirectory\visuals.xml","$WorkDirectory\visuals.swf") 'swf'
$ids=($jobs|ForEach-Object id)-join ','
Invoke-Ffdec @('-onerror','abort','-selectid',$ids,'-format','sprite:png','-export','sprite',"$WorkDirectory\png","$WorkDirectory\visuals.swf") 'png'
$selection=($jobs|ForEach-Object{"$($_.id):1"})-join ','
Invoke-Ffdec @('-onerror','abort','-selectid',$ids,'-select',$selection,'-format','sprite:svg','-export','sprite',"$WorkDirectory\svg","$WorkDirectory\visuals.swf") 'svg'
$jobs.ToArray()|ConvertTo-Json -Depth 8|Set-Content "$WorkDirectory\jobs.json" -Encoding utf8NoBOM
if($EnvironmentOnly) {
    & (Join-Path $PSScriptRoot 'pack-toxic-environment.ps1') -WorkDirectory $WorkDirectory
} else {
    & (Join-Path $PSScriptRoot 'pack-toxic-visuals.ps1') -WorkDirectory $WorkDirectory
}
