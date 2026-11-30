param(
    [string]$JavaExe = $env:JAVA_EXE,
    [string]$FfdecJar = $env:FFDEC_JAR,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'ninja-ui-work'),
    [switch]$GameplayOnly
)
$ErrorActionPreference = 'Stop'
if (-not $JavaExe) { $JavaExe = (Get-Command java -ErrorAction Stop).Source }
if (-not (Test-Path -LiteralPath $FfdecJar)) { throw 'Set FFDEC_JAR to ffdec.jar.' }
$repo = Split-Path $PSScriptRoot -Parent
$output = Join-Path $repo 'rust\assets\finalninja\ui'
New-Item -ItemType Directory -Force $WorkDirectory, $output | Out-Null
function Invoke-Ffdec([string[]]$Arguments, [string]$Log) {
    & $JavaExe -Xmx3g '-Djava.awt.headless=true' -jar $FfdecJar @Arguments *> "$WorkDirectory\$Log.log"
    if ($LASTEXITCODE -ne 0) { throw "FFDec failed: $WorkDirectory\$Log.log" }
}
Invoke-Ffdec @('-swf2xml', "$repo\decomps\finalninja\game.swf", "$WorkDirectory\source.xml") 'xml'
[xml]$xml = Get-Content "$WorkDirectory\source.xml" -Raw
$tags = $xml.swf.tags
$sprites = @{}
$definitions = @{}
foreach ($tag in $tags.item) {
    if ($tag.type -eq 'DefineSpriteTag') { $sprites[[int]$tag.spriteId] = $tag }
    if ($tag.type -notlike 'Define*') { continue }
    foreach ($attribute in @('spriteId', 'shapeId', 'characterID', 'fontId')) {
        if ($tag.HasAttribute($attribute)) { $definitions[[int]$tag.GetAttribute($attribute)] = $tag; break }
    }
}

# Merge move tags before snapshotting. This preserves inherited matrices,
# color transforms, filters, masks, and depth ordering rather than guessing layout.
function Get-DisplayList($Timeline, [int]$Wanted) {
    $display = @{}
    $frame = 1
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
$manifest = [ordered]@{
    fps = [double]$xml.swf.frameRate
    source = 'decomps/finalninja/game.swf'
    resources = [ordered]@{}
    screens = [ordered]@{}
    popup_in = @()
    popup_out = @()
}
$script:nextId = 30000
$jobs = [Collections.Generic.List[object]]::new()
function Add-Resource([string]$Name, $Display, [int]$Frames = 1, [int]$SourceId = 0, [int]$SourceFrame = 1) {
    $id = $script:nextId++
    $sprite = $xml.CreateElement('item')
    $sprite.SetAttribute('type', 'DefineSpriteTag')
    $sprite.SetAttribute('spriteId', [string]$id)
    $sprite.SetAttribute('frameCount', [string]$Frames)
    $sprite.SetAttribute('forceWriteAsLong', 'true')
    $sub = $xml.CreateElement('subTags')
    [void]$sprite.AppendChild($sub)
    foreach ($node in $Display) { [void]$sub.AppendChild($node.CloneNode($true)) }
    for ($i = 0; $i -lt $Frames; $i++) {
        $show = $xml.CreateElement('item'); $show.SetAttribute('type', 'ShowFrameTag')
        [void]$sub.AppendChild($show)
    }
    $end = $xml.CreateElement('item'); $end.SetAttribute('type', 'EndTag')
    [void]$sub.AppendChild($end)
    [void]$tags.InsertBefore($sprite, $tags.LastChild)
    $jobs.Add(@{ name = $Name; id = $id; source_id = $SourceId; source_frame = $SourceFrame; count = $Frames })
}
$actions = @{
    1775='select'; 1780='scores'; 1785='credits'; 1790='help'; 1794='title'
    1797='play'; 1754='select'; 1757='next'; 1760='retry'; 1763='submit'
    1766='quit'; 1769='ending'; 1798='resume'; 1803='resume'
    1808='previous-help'; 1811='next-help'; 1903='pause'; 1909='game-help'
    1919='music'; 1927='effects'; 118='nitrome'
}
function Get-Buttons($Display) {
    return ,@($Display | Where-Object { $actions.ContainsKey([int]$_.characterId) } | ForEach-Object {
        $node = $_
        [ordered]@{
            id = [int]$node.characterId; action = $actions[[int]$node.characterId]
            x = [double]$node.matrix.translateX / 20
            y = [double]$node.matrix.translateY / 20
            scale_x = $(if ($node.matrix.hasScale -eq 'true') { [double]$node.matrix.scaleX } else { 1.0 })
            scale_y = $(if ($node.matrix.hasScale -eq 'true') { [double]$node.matrix.scaleY } else { 1.0 })
        }
    })
}
function Add-Screen([string]$Name, [int]$SourceId, [int]$Frame, [int]$Length = 1) {
    $timeline = if ($SourceId -eq 0) { $tags.item } else { $sprites[$SourceId].subTags.item }
    $display = Get-DisplayList $timeline $Frame
    $buttons = Get-Buttons $display
    $static = @($display | Where-Object {
        -not $actions.ContainsKey([int]$_.characterId) -and
        [int]$_.characterId -notin @(116, 1894, 1820, 1814, 275, 2089, 1992) -and
        ($SourceId -ne 0 -or [int]$_.depth -lt 170)
    })
    Add-Resource $Name $static $Length $SourceId $Frame
    $manifest.screens[$Name] = [ordered]@{ source_id=$SourceId; source_frame=$Frame; buttons=$buttons }
}
Add-Screen 'intro' 0 21 73
Add-Screen 'title' 0 31
Add-Screen 'credits' 0 41
Add-Screen 'help' 0 51
Add-Screen 'scores' 0 61
Add-Screen 'select' 0 81
Add-Screen 'ending' 0 91 766
Add-Screen 'complete' 1896 2
Add-Screen 'dead' 1896 16
Add-Screen 'final' 1896 30
Add-Screen 'paused' 1896 46
Add-Screen 'game-help' 1896 61
$helpLengths = @(75, 56, 75, 75, 53, 95)
for ($page = 1; $page -le 6; $page++) { Add-Screen "help-$page" 1894 $page $helpLengths[$page - 1] }
Add-Screen 'offline-message' 276 1
Add-Screen 'ending-panel' 2091 1
$manifest.ending_panel = @(foreach ($frame in 752..766) {
    $display = Get-DisplayList $sprites[2092].subTags.item $frame
    $node = $display | Where-Object depth -eq '8'
    @{
        x = 275 + [double]$node.matrix.translateX / 20
        y = 200 + [double]$node.matrix.translateY / 20
        alpha = $(if ($node.colorTransform.hasMultTerms -eq 'true') { [double]$node.colorTransform.alphaMultTerm / 256 } else { 1.0 })
    }
})
# These nested controls and the dynamic score are rendered interactively by
# Rust; otherwise FFDec would bake their running button timelines into the film.
foreach ($node in @($sprites[2091].subTags.item | Where-Object {
    $_.type -like 'PlaceObject*' -and [int]$_.characterId -in @(1794, 1763, 2089)
})) { [void]$sprites[2091].subTags.RemoveChild($node) }

$gameDisplay = Get-DisplayList $tags.item 101
$manifest.screens['hud'] = @{ source_id=0; source_frame=101; buttons=(Get-Buttons $gameDisplay) }
foreach ($health in 0..3) {
    Add-Resource "hud-health-$health" (Get-DisplayList $sprites[2103].subTags.item (4 - $health)) 1 2103 (4 - $health)
}
foreach ($entry in @(
    @('hud-score', 2107, 'score'),
    @('hud-alert', 2111, 'alert_time'),
    @('hud-boss', 2118, 'bar')
)) {
    $display = Get-DisplayList $sprites[$entry[1]].subTags.item 1
    $static = @($display | Where-Object { $_.GetAttribute('name') -ne $entry[2] })
    Add-Resource $entry[0] $static 1 $entry[1] 1
}
Add-Resource 'hud-boss-bar' (Get-DisplayList $sprites[2117].subTags.item 1) 1 2117 1
Add-Resource 'hud-sky' @($gameDisplay | Where-Object depth -eq '2') 1 0 101
$back = Get-DisplayList $sprites[338].subTags.item 1
Add-Resource 'hud-buildings-1' @($back | Where-Object name -eq 'buildings_1') 1 338 1
Add-Resource 'hud-buildings-2' @($back | Where-Object name -eq 'buildings_2') 1 338 1
$display = Get-DisplayList $sprites[2115].subTags.item 1
Add-Resource 'hud-help-panel' @($display | Where-Object name -ne 'message_text') 1 2115 1
$manifest.hud_help_in = @(foreach ($frame in 10..15) {
    $display = Get-DisplayList $sprites[2116].subTags.item $frame
    [double]$display[0].matrix.translateY / 20
})
$manifest.hud_help_out = @(foreach ($frame in 26..30) {
    $display = Get-DisplayList $sprites[2116].subTags.item $frame
    [double]$display[0].matrix.translateY / 20
})
foreach ($boss in 1..2) {
    $id = if ($boss -eq 1) { 2128 } else { 2133 }
    Add-Resource "hud-boss-intro-$boss" @($gameDisplay | Where-Object characterId -eq $id) 101 $id 1
}
foreach ($id in ($actions.Keys | Sort-Object)) {
    $sprite = $sprites[$id]
    if (-not $sprite) { throw "Missing UI button $id" }
    $frame = 1
    $labels = @{}
    foreach ($tag in $sprite.subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $labels[$tag.GetAttribute('name')] = $frame }
        if ($tag.type -eq 'ShowFrameTag') { $frame++ }
    }
    if ($labels.Count -eq 0) { $labels['_up'] = 1; $labels['_over'] = 1 }
    foreach ($label in ($labels.Keys | Sort-Object)) {
        if ($label -notmatch '^_(up|over|down|on_up|on_over|off_up|off_over)$') { continue }
        Add-Resource "button-$id$label" (Get-DisplayList $sprite.subTags.item $labels[$label]) 1 $id $labels[$label]
    }
}

# Level numbers use the actual SWF EditText and embedded font, not a platform
# font with similar appearance. Locked buttons remain "??", as in the AS class.
$levelDisplay = Get-DisplayList $tags.item 81
$manifest.levels = @($levelDisplay | Where-Object characterId -eq '116' | ForEach-Object {
    @{ level=[int]$_.GetAttribute('name').Substring(6); x=[double]$_.matrix.translateX/20; y=[double]$_.matrix.translateY/20; scale_x=[double]$_.matrix.scaleX }
})
foreach ($level in 0..20) {
    foreach ($state in @('up', 'over')) {
        if ($level -eq 0 -and $state -eq 'over') { continue }
        $text = $definitions[115].CloneNode($true)
        $textId = $script:nextId++
        $text.SetAttribute('characterID', [string]$textId)
        $text.SetAttribute('initialText', $(if ($level -eq 0) { '??' } else { '{0:00}' -f $level }))
        if ($state -eq 'over') {
            $text.textColor.SetAttribute('red', '253')
            $text.textColor.SetAttribute('green', '0')
            $text.textColor.SetAttribute('blue', '110')
        }
        [void]$tags.InsertBefore($text, $tags.LastChild)
        $display = Get-DisplayList $sprites[116].subTags.item 1
        foreach ($node in $display) {
            if ($node.characterId -eq '115') { $node.SetAttribute('characterId', [string]$textId) }
        }
        Add-Resource "level-$level-$state" $display 1 116 1
    }
}
$frame = 1
foreach ($tag in $sprites[1897].subTags.item) {
    if ($tag.type -eq 'ShowFrameTag') {
        $dl = Get-DisplayList $sprites[1897].subTags.item $frame
        $offset = [double]$dl[0].matrix.translateX / 20
        if ($frame -ge 2 -and $frame -le 10) { $manifest.popup_in += $offset }
        if ($frame -ge 11) { $manifest.popup_out += $offset }
        $frame++
    }
}

if ($GameplayOnly) { $jobs = @($jobs | Where-Object name -Like 'hud-*') }
[IO.File]::WriteAllText("$WorkDirectory\ui.xml", $xml.OuterXml, [Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf', "$WorkDirectory\ui.xml", "$WorkDirectory\ui.swf") 'swf'
$ids = ($jobs | ForEach-Object id) -join ','
foreach ($directory in @('png', 'svg', 'fonts')) {
    $path = Join-Path $WorkDirectory $directory
    if (Test-Path $path) { Remove-Item -LiteralPath $path -Recurse -Force }
}
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $ids, '-format', 'sprite:png', '-export', 'sprite', "$WorkDirectory\png", "$WorkDirectory\ui.swf") 'png'
# A one-frame copy avoids FFDec's prefixed -select SVG bug and exporting
# hundreds of redundant ending vectors just to read their registration.
foreach ($sprite in @($tags.item | Where-Object { $_.type -eq 'DefineSpriteTag' -and [int]$_.spriteId -ge 30000 })) {
    $sprite.SetAttribute('frameCount', '1')
    $seen = $false
    foreach ($show in @($sprite.subTags.item | Where-Object type -eq 'ShowFrameTag')) {
        if ($seen) { [void]$sprite.subTags.RemoveChild($show) }
        $seen = $true
    }
}
[IO.File]::WriteAllText("$WorkDirectory\registration.xml", $xml.OuterXml, [Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf', "$WorkDirectory\registration.xml", "$WorkDirectory\registration.swf") 'registration'
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $ids, '-format', 'sprite:svg', '-export', 'sprite', "$WorkDirectory\svg", "$WorkDirectory\registration.swf") 'svg'
Invoke-Ffdec @('-selectid', '27,50,114,1812,2105', '-format', 'font:ttf', '-export', 'font', "$WorkDirectory\fonts", "$repo\decomps\finalninja\game.swf") 'font'
Copy-Item (Get-ChildItem "$WorkDirectory\fonts" -Recurse -Filter '1812_*.ttf' | Select-Object -First 1).FullName "$output\score.ttf" -Force
Copy-Item (Get-ChildItem "$WorkDirectory\fonts" -Recurse -Filter '114_*.ttf' | Select-Object -First 1).FullName "$output\menu.ttf" -Force
Copy-Item (Get-ChildItem "$WorkDirectory\fonts" -Recurse -Filter '2105_*.ttf' | Select-Object -First 1).FullName "$output\hud.ttf" -Force
Copy-Item (Get-ChildItem "$WorkDirectory\fonts" -Recurse -Filter '50_*.ttf' | Select-Object -First 1).FullName "$output\alert.ttf" -Force
Copy-Item (Get-ChildItem "$WorkDirectory\fonts" -Recurse -Filter '27_*.ttf' | Select-Object -First 1).FullName "$output\message.ttf" -Force
if ($GameplayOnly) {
    $existing = Get-Content "$output\menus.json" -Raw | ConvertFrom-Json -AsHashtable
    $existing.hud_help_in = $manifest.hud_help_in
    $existing.hud_help_out = $manifest.hud_help_out
    $manifest = $existing
}
$pngDirs = @(Get-ChildItem "$WorkDirectory\png" -Directory)
$svgDirs = @(Get-ChildItem "$WorkDirectory\svg" -Directory)
foreach ($job in $jobs) {
    $pattern = "^DefineSprite_$($job.id)(_|$)"
    $png = $pngDirs | Where-Object Name -Match $pattern | Select-Object -First 1
    $svg = $svgDirs | Where-Object Name -Match $pattern | Select-Object -First 1
    if (-not $png -or -not $svg) { throw "Missing UI export: $($job.name)" }
    [xml]$vector = Get-Content (Join-Path $svg.FullName '1.svg') -Raw
    $group = $vector.DocumentElement.ChildNodes | Where-Object LocalName -eq 'g' | Select-Object -First 1
    $offset = @(0.0, 0.0)
    if ($group.transform -match '^matrix\(([^)]+)\)') {
        $matrix = $Matches[1].Split(',') | ForEach-Object { [double]::Parse($_.Trim(), [cultureinfo]::InvariantCulture) }
        $offset = @(-$matrix[4], -$matrix[5])
    }
    if ($job.name -like 'hud-boss-intro-*') {
        # FFDec's PNG renderer pads this timeline's horizontal blur by 50px
        # on each side; its SVG bounds omit that padding.
        $bytes = [IO.File]::ReadAllBytes((Join-Path $png.FullName '1.png'))
        [array]::Reverse($bytes, 16, 4)
        $pngWidth = [BitConverter]::ToUInt32($bytes, 16)
        $svgWidth = [double]::Parse($vector.DocumentElement.width.Replace('px', ''), [cultureinfo]::InvariantCulture)
        $offset[0] -= ($pngWidth - [math]::Ceiling($svgWidth)) / 2
    }
    $destination = Join-Path $output $job.name
    New-Item -ItemType Directory -Force $destination | Out-Null
    $files = @(Get-ChildItem $png.FullName -Filter '*.png' | Sort-Object { [int]$_.BaseName })
    if ($files.Count -ne $job.count) { throw "Wrong frame count for $($job.name): $($files.Count)" }
    foreach ($file in $files) { Copy-Item $file.FullName $destination -Force }
    $manifest.resources[$job.name] = [ordered]@{
        source_id=$job.source_id; source_frame=$job.source_frame
        x=$offset[0]; y=$offset[1]
        frames=@($files | ForEach-Object { "ui/$($job.name)/$($_.Name)" })
    }
}
$metadata = ($manifest | ConvertTo-Json -Depth 12).Replace("`r`n", "`n")
[IO.File]::WriteAllText("$output\menus.json", $metadata + "`n", [Text.UTF8Encoding]::new($false))
Write-Host "Restored $($jobs.Count) UI resources at $output; gameplay manifests untouched."
