param(
    [Parameter(Mandatory)][string]$JavaExe,
    [Parameter(Mandatory)][string]$FfdecJar,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'toxic-menu-work'),
    [string[]]$Only = @(),
    [string]$OutputDirectory,
    [switch]$ReuseFrames
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$output = if ($OutputDirectory) { $OutputDirectory } else { Join-Path $repo 'rust\assets\toxic2\menus' }
New-Item -ItemType Directory -Force $WorkDirectory, $output | Out-Null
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
$actions = @{
    1931='play'; 1560='help'; 1922='options'; 2169='scores'; 1002='credits'
    384='back'; 385='map'; 1921='next'; 2134='secret'; 2123='retry'
    939='resume'; 940='ending'; 884='clear-game'; 887='clear-cells'
    1926='pause'; 1920='music'; 1517='effects'; 1565='help-next'
    1568='help-previous'; 2126='submit'
}
function Get-Display($Timeline, [int]$Wanted) {
    $display = @{}; $frame = 1
    foreach ($tag in $Timeline) {
        $depth = [int]$tag.depth
        if ($tag.type -like 'RemoveObject*') { $display.Remove($depth) }
        if ($tag.type -like 'PlaceObject*') {
            if ($tag.placeFlagMove -ne 'true' -or -not $display.ContainsKey($depth)) {
                $display[$depth] = $tag.CloneNode($true)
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
            }
            $display[$depth].SetAttribute('placeFlagMove', 'false')
        }
        if ($tag.type -eq 'ShowFrameTag') {
            if ($frame -eq $Wanted) { break }
            $frame++
        }
    }
    return ,@($display.Keys | Sort-Object | ForEach-Object { $display[$_] })
}
function Get-Labels([int]$Id) {
    $result = @{}; $frame = 1
    foreach ($tag in $sprites[$Id].subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $result[$tag.GetAttribute('name')] = $frame }
        if ($tag.type -eq 'ShowFrameTag') { $frame++ }
    }
    return $result
}
$script:nextId = 30000
$jobs = [Collections.Generic.List[object]]::new()
$manifest = [ordered]@{ fps=30; source='games/toxic2.swf'; resources=[ordered]@{}; screens=[ordered]@{} }
$globalSource=Get-Content "$repo\decomps\toxic2\scripts\__Packages\com\nitrome\toxic\Global.as" -Raw
foreach ($name in @('level_names','secret_names','powercell_count','secret_powercell_count')) {
    $match=[regex]::Match($globalSource,"static var $name = new Array\((.*?)\);")
    $manifest[$name]=@($match.Groups[1].Value.Split(',')|ForEach-Object{
        if ($_ -match '^"') { $_.Trim('"').Replace("\'","'") } else { [int]$_ }
    })
}
$script:cache = @{}
$script:displayCache = @{}
$script:stops = @{}
function New-Sprite($Display) {
    $id = $script:nextId++
    $sprite = $xml.CreateElement('item')
    foreach ($pair in @{type='DefineSpriteTag'; spriteId="$id"; frameCount='1'; forceWriteAsLong='true'; hasEndTag='true'}.GetEnumerator()) {
        $sprite.SetAttribute($pair.Key, $pair.Value)
    }
    $sub = $xml.CreateElement('subTags'); [void]$sprite.AppendChild($sub)
    foreach ($node in $Display) { [void]$sub.AppendChild($node.CloneNode($true)) }
    $show = $xml.CreateElement('item'); $show.SetAttribute('type', 'ShowFrameTag'); [void]$sub.AppendChild($show)
    $end = $xml.CreateElement('item'); $end.SetAttribute('type', 'EndTag'); [void]$sub.AppendChild($end)
    [void]$tags.InsertBefore($sprite, $tags.LastChild)
    return $id
}
function Get-ChildFrame([int]$Id, [int]$Age) {
    if (-not $script:stops.ContainsKey($Id)) {
        $frame = 1; $stop = [int]$sprites[$Id].frameCount
        foreach ($tag in $sprites[$Id].subTags.item) {
            if ($tag.type -eq 'DoActionTag' -and $tag.actionBytes -eq '0700') { $stop = $frame; break }
            if ($tag.type -eq 'ShowFrameTag') { $frame++ }
        }
        $script:stops[$Id] = $stop
    }
    $stop = $script:stops[$Id]
    if ($stop -lt [int]$sprites[$Id].frameCount) { return [Math]::Min($Age + 1, $stop) }
    return 1 + ($Age % [Math]::Max(1, [int]$sprites[$Id].frameCount))
}
# Snapshot the display tree, not the exporter clock. FFDec does not execute
# stop()/gotoAndStop(), which otherwise alternates the two completion buttons.
function Convert-Display($Display, [int]$Age, [double]$X, [double]$Y, [double]$SX, [double]$SY, $Buttons, $Texts) {
    $result = [Collections.Generic.List[object]]::new()
    foreach ($original in $Display) {
        $node = $original.CloneNode($true)
        $id = [int]$node.characterId
        $instance = $node.GetAttribute('name')
        if ($instance -in @('map_text','powercell_text')) { continue }
        # TitleScreenAnim's AS2 constructor / onEnterFrame, in source twips.
        if ($instance -eq 'pipes') { $node.matrix.SetAttribute('translateX',[string](20 - $Age * 20)) }
        if ($instance -eq 'big_pipes') { $node.matrix.SetAttribute('translateX',[string](-$Age * 40)) }
        if ($instance -eq 'acid_clip') {
            $node.matrix.SetAttribute('translateX',[string](-($Age % 32)*20))
            $node.matrix.SetAttribute('translateY','6800')
        }
        if ($instance -eq 'smoke_bubble_holder') {
            $node.matrix.SetAttribute('translateX',[string](-11000-$Age*20))
            $node.matrix.SetAttribute('translateY','6800')
        }
        if ($instance -eq 'wall_overlay') { $node.matrix.SetAttribute('translateY','4180') }
        $mx = $node.matrix
        $px = $X + [double]$mx.translateX / 20 * $SX
        $py = $Y + [double]$mx.translateY / 20 * $SY
        $sx2 = $SX; $sy2 = $SY
        if ($mx.hasScale -eq 'true') { $sx2 *= [double]$mx.scaleX; $sy2 *= [double]$mx.scaleY }
        if ($actions.ContainsKey($id) -or $instance -match '^level_(\d+)_(\d)$') {
            $action = $actions[$id]
            if ($instance -match '^level_(\d+)_(\d)$') { $action = "level:$($Matches[1]):$($Matches[2])" }
            $Buttons.Add([ordered]@{ id=$id; action=$action; x=$px; y=$py; sx=$sx2; sy=$sy2 })
            continue
        }
        if ($id -eq 364) {
            $bytes = [string]$node.clipActions.clipActionRecords.item.actionBytes
            $ascii = [Text.Encoding]::Latin1.GetString([Convert]::FromHexString($bytes))
            if ($ascii -match "text`0`0([^`0]*)`0") {
                $text=$Matches[1]
                $Texts.Add([ordered]@{ text=$text; x=$px; y=$py; sx=$sx2; sy=$sy2; centered=($ascii -match "centered`0\x05\x01") })
            }
            continue
        }
        if ($sprites.ContainsKey($id)) {
            $frame = Get-ChildFrame $id $Age
            $displayKey = "$id/$frame"
            if (-not $script:displayCache.ContainsKey($displayKey)) { $script:displayCache[$displayKey] = Get-Display $sprites[$id].subTags.item $frame }
            $children = $script:displayCache[$displayKey]
            $converted = Convert-Display $children $Age $px $py $sx2 $sy2 $Buttons $Texts
            $key = "$id/$frame/" + (($converted | ForEach-Object OuterXml) -join '')
            if (-not $script:cache.ContainsKey($key)) { $script:cache[$key] = New-Sprite $converted }
            $node.SetAttribute('characterId', [string]$script:cache[$key])
        }
        $clip = $node.SelectSingleNode('clipActions')
        if ($clip) { [void]$node.RemoveChild($clip); $node.SetAttribute('placeFlagHasClipActions','false') }
        $result.Add($node)
    }
    return ,$result.ToArray()
}
function Add-Resource([string]$Name, [int]$SourceId, [int]$Frame, [int]$Length=1) {
    $timeline = if ($SourceId -eq 0) { $tags.item } else { $sprites[$SourceId].subTags.item }
    $base = Get-Display $timeline $Frame
    $buttons = [Collections.Generic.List[object]]::new()
    $texts = [Collections.Generic.List[object]]::new()
    $snapshots = [Collections.Generic.List[object]]::new()
    $textFrames = [Collections.Generic.List[object]]::new()
    for ($age=0; $age -lt $Length; $age++) {
        $b=[Collections.Generic.List[object]]::new(); $t=[Collections.Generic.List[object]]::new()
        $display = Convert-Display $base $age 0 0 1 1 $b $t
        if ($age -eq 0) { $buttons=$b; $texts=$t }
        $textFrames.Add($t.ToArray())
        $snapshots.Add($display)
    }
    $id = New-Sprite $snapshots[0]
    $sprite = $tags.item | Where-Object { $_.type -eq 'DefineSpriteTag' -and $_.spriteId -eq $id }
    $sprite.SetAttribute('frameCount', [string]$Length)
    $sub=$sprite.subTags; $sub.RemoveAll()
    for ($age=0; $age -lt $Length; $age++) {
        if ($age -gt 0) {
            foreach ($old in $snapshots[$age-1]) {
                $remove=$xml.CreateElement('item'); $remove.SetAttribute('type','RemoveObject2Tag'); $remove.SetAttribute('depth',[string]$old.depth); [void]$sub.AppendChild($remove)
            }
        }
        foreach ($node in $snapshots[$age]) { [void]$sub.AppendChild($node.CloneNode($true)) }
        $show=$xml.CreateElement('item'); $show.SetAttribute('type','ShowFrameTag'); [void]$sub.AppendChild($show)
    }
    $end=$xml.CreateElement('item'); $end.SetAttribute('type','EndTag'); [void]$sub.AppendChild($end)
    $jobs.Add(@{name=$Name;id=$id;source_id=$SourceId;source_frame=$Frame;count=$Length;texts=$texts.ToArray();text_frames=$textFrames.ToArray()})
    Write-Host "Snapshot $Name ($Length frames)"
    return ,$buttons.ToArray()
}
foreach ($screen in @(@('title',40,60),@('help',60,560),@('options',90,1),@('map',100,1),@('credits',50,1),@('scores',70,1))) {
    if ($Only.Count -gt 0 -and $screen[0] -notin $Only) { continue }
    $buttons = Add-Resource $screen[0] 0 $screen[1] $screen[2]
    $manifest.screens[$screen[0]]=@{ resource=$screen[0]; buttons=$buttons; source_frame=$screen[1] }
}
$labels=Get-Labels 2140
foreach ($name in @('game_over','level_complete','level_complete_found_secret','secret_level_complete','game_complete','all_secret_complete','game_paused')) {
    if ($Only.Count -gt 0 -and $name -notin $Only) { continue }
    $buttons=Add-Resource $name 2140 $labels[$name] 1
    $manifest.screens[$name]=@{resource=$name;buttons=$buttons;source_frame=$labels[$name]}
}
if ($Only.Count -eq 0 -or 'background-layers' -in $Only) {
    $background=Get-Display $sprites[2312].subTags.item 1
    $acid=Get-Display $sprites[2311].subTags.item 1
    $layers=@(
        @('title-base',@($background|Where-Object characterId -eq '10'),1),
        @('title-pipes',@($background|Where-Object characterId -eq '2307'),1),
        @('title-big-pipes',@($background|Where-Object characterId -eq '2310'),1),
        @('title-wall',@($acid|Where-Object characterId -eq '67'),1),
        @('title-acid',@($acid|Where-Object characterId -eq '95'),32),
        @('title-smoke',@($acid|Where-Object characterId -eq '218'),32)
    )
    foreach ($layer in $layers) {
        $id=New-Sprite $layer[1]
        $sprites[$id]=$tags.item|Where-Object { $_.type -eq 'DefineSpriteTag' -and $_.spriteId -eq $id }
        [void](Add-Resource $layer[0] $id 1 $layer[2])
    }
    foreach ($entry in @(@('title',40),@('map',100),@('options',90),@('credits',50),@('scores',70))) {
        $display=@((Get-Display $tags.item $entry[1])|Where-Object characterId -ne '2312')
        $id=New-Sprite $display
        $sprites[$id]=$tags.item|Where-Object { $_.type -eq 'DefineSpriteTag' -and $_.spriteId -eq $id }
        $buttons=Add-Resource "foreground-$($entry[0])" $id 1 1
        $manifest.screens[$entry[0]]=@{resource="foreground-$($entry[0])";buttons=$buttons;source_frame=$entry[1]}
    }
}
$buttonIds=@($manifest.screens.Values | ForEach-Object { $_.buttons } | ForEach-Object { [int]$_.id } | Sort-Object -Unique)
foreach ($id in $buttonIds) {
    $labels=Get-Labels $id
    foreach ($state in @('up','over','off','off-over')) {
        $sourceLabel=$state
        if ($id -in @(1920,1517)) {
            $sourceLabel=@{up='_on_up';over='_on_over';off='_off_up';'off-over'='_off_over'}[$state]
        }
        if ($labels.ContainsKey($sourceLabel)) { [void](Add-Resource "button-$id-$state" $id $labels[$sourceLabel]) }
    }
}
[IO.File]::WriteAllText("$WorkDirectory\menus.xml",$xml.OuterXml,[Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf',"$WorkDirectory\menus.xml","$WorkDirectory\menus.swf") 'swf'
$ids=($jobs | ForEach-Object id) -join ','
@{manifest=$manifest;jobs=$jobs.ToArray()}|ConvertTo-Json -Depth 20|Set-Content "$WorkDirectory\pending.json" -Encoding utf8NoBOM
foreach ($directory in @("$WorkDirectory\png","$WorkDirectory\svg")) {
    if (-not $ReuseFrames -and (Test-Path $directory)) { Remove-Item -LiteralPath $directory -Recurse -Force }
}
$pngArgs=@('-onerror','abort','-selectid',$ids)
if ($ReuseFrames) {
    $missing=[Collections.Generic.List[string]]::new()
    $missingIds=[Collections.Generic.List[string]]::new()
    foreach ($job in $jobs) {
        $directory=Join-Path "$WorkDirectory\png" "DefineSprite_$($job.id)"
        $first=1
        while (Test-Path (Join-Path $directory "$first.png")) { $first++ }
        if ($first -le $job.count) {
            $missing.Add("$($job.id):$first-$($job.count)")
            $missingIds.Add([string]$job.id)
        }
    }
    $pngArgs=@('-onerror','abort','-selectid',($missingIds -join ','),'-select',($missing -join ','))
}
if (-not $ReuseFrames -or $missingIds.Count -gt 0) {
    Invoke-Ffdec ($pngArgs+@('-format','sprite:png','-export','sprite',"$WorkDirectory\png","$WorkDirectory\menus.swf")) 'png'
}
$selection=($jobs|ForEach-Object{"$($_.id):1"}) -join ','
Invoke-Ffdec @('-onerror','abort','-selectid',$ids,'-select',$selection,'-format','sprite:svg','-export','sprite',"$WorkDirectory\svg","$WorkDirectory\menus.swf") 'svg'
$pngDirs=@(Get-ChildItem "$WorkDirectory\png" -Directory)
$svgDirs=@(Get-ChildItem "$WorkDirectory\svg" -Directory)
Add-Type -AssemblyName System.Drawing
foreach ($job in $jobs) {
    $pattern="^DefineSprite_$($job.id)(_|$)"
    $png=$pngDirs|Where-Object Name -Match $pattern|Select-Object -First 1
    $svg=$svgDirs|Where-Object Name -Match $pattern|Select-Object -First 1
    if (-not $png -or -not $svg) { throw "Missing $($job.name)" }
    [xml]$vector=Get-Content (Join-Path $svg.FullName '1.svg') -Raw
    $group=$vector.DocumentElement.ChildNodes|Where-Object LocalName -eq 'g'|Select-Object -First 1
    $offset=@(0.0,0.0)
    if ($group.transform -match '^matrix\(([^)]+)\)') {
        $matrix=$Matches[1].Split(',')|ForEach-Object {[double]::Parse($_.Trim(),[cultureinfo]::InvariantCulture)}
        $offset=@(-$matrix[4],-$matrix[5])
    }
    $dest=Join-Path $output $job.name; New-Item -ItemType Directory -Force $dest|Out-Null
    $files=@(Get-ChildItem $png.FullName -Filter '*.png'|Sort-Object {[int]$_.BaseName})
    if ($files.Count -ne $job.count) { throw "Wrong frame count: $($job.name)" }
    foreach ($file in $files) {
        if ($job.source_id -eq 0) {
            $bitmap=[Drawing.Bitmap]::new(550,400)
            $graphics=[Drawing.Graphics]::FromImage($bitmap)
            $image=[Drawing.Image]::FromFile($file.FullName)
            $graphics.DrawImageUnscaled($image,[int][Math]::Round($offset[0]),[int][Math]::Round($offset[1]))
            $bitmap.Save((Join-Path $dest $file.Name),[Drawing.Imaging.ImageFormat]::Png)
            $image.Dispose();$graphics.Dispose();$bitmap.Dispose()
        } else { Copy-Item $file.FullName $dest -Force }
    }
    if ($job.source_id -eq 0) { $offset=@(0.0,0.0) }
    $manifest.resources[$job.name]=[ordered]@{source_id=$job.source_id;source_frame=$job.source_frame;x=$offset[0];y=$offset[1];frames=@($files|ForEach-Object{"menus/$($job.name)/$($_.Name)"});texts=$job.texts;text_frames=$job.text_frames}
}
if ($manifest.resources.Contains('game_paused')) {
    foreach ($entry in @(@('confirm_game','clear saved game?',884),@('confirm_cells','clear power cells?',887))) {
        $resource=$manifest.resources['game_paused']|ConvertTo-Json -Depth 16|ConvertFrom-Json -AsHashtable
        $resource.texts[0].text=$entry[1]
        $resource.text_frames[0][0].text=$entry[1]
        $manifest.resources[$entry[0]]=$resource
        $buttons=$manifest.screens['game_paused'].buttons|ConvertTo-Json -Depth 8|ConvertFrom-Json -AsHashtable
        foreach ($button in $buttons) {
            if ($button.action -eq 'map') { $button.id=384; $button.x=0; $button.y=145 }
            if ($button.action -eq 'resume') { $button.id=$entry[2]; $button.x=0; $button.y=102 }
        }
        $manifest.screens[$entry[0]]=@{resource=$entry[0];buttons=$buttons;source_frame=101}
    }
}
if ($Only.Count -gt 0 -and (Test-Path "$output\menus.json")) {
    $previous=Get-Content "$output\menus.json" -Raw|ConvertFrom-Json -AsHashtable
    foreach ($key in $manifest.resources.Keys) { $previous.resources[$key]=$manifest.resources[$key] }
    foreach ($key in $manifest.screens.Keys) { $previous.screens[$key]=$manifest.screens[$key] }
    foreach ($key in @('level_names','secret_names','powercell_count','secret_powercell_count')) { $previous[$key]=$manifest[$key] }
    $manifest=$previous
}
$manifest|ConvertTo-Json -Depth 16|Set-Content "$output\menus.json" -Encoding utf8NoBOM
Write-Host "Restored $($jobs.Count) original Toxic menu resources; gameplay assets unchanged."
