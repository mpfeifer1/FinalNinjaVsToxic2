param([Parameter(Mandatory=$true)][string]$Tools)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
Set-Location $root
$out = 'rust\assets\toxic2'
$java = Join-Path $Tools 'java\jdk-21.0.13.1+2-jre\bin\java.exe'
$ffdec = Join-Path $Tools 'ffdec\ffdec.jar'
if (!(Test-Path "$out\original\timeline.xml")) {
    & $java -jar $ffdec -format image:png,sound:wav -export image,sound,symbolClass "$out\original" 'games\toxic2.swf' | Out-Null
    & $java -jar $ffdec -swf2xml 'games\toxic2.swf' "$out\original\timeline.xml" | Out-Null
}
[xml]$xml = Get-Content "$out\original\timeline.xml" -Raw
$links = @{}
Get-Content "$out\original\symbolClass\*" | ForEach-Object {
    $a = $_.Split(';')
    $links[$a[1].Trim('"')] = [int]$a[0]
}
$names = @('player','basic_bomb','platform_bomb','digger_bomb','walker_bomb','basic_robot','wheelie_robot','bomber_robot','zapper_robot','stinger_robot','flyer_robot','spider','hive','fish','cannon','moving_cannon','tall_cannon','wheel_robot','shooter_robot','digger_robot','boss1','boss2','boss_head','bot','medipak','powercell','info_point','first_info_point','levelend','levelbonus','holo_button','holo_tile','mine','door','first_door','collapsing_platform','bomb_spawner','collect_basic','collect_platform','collect_digger','collect_walker','explosion1','explosion2','explosion3','explosion4','explosion5','bullet','boss_bullet','shooter_bullet','boss_missile','drip')
$ids = [System.Collections.Generic.HashSet[int]]::new()
$animations = @{}
foreach ($name in $names) {
    $id = $links[$name]
    if (!$id) { continue }
    [void]$ids.Add($id)
    $node = $xml.SelectSingleNode("//item[@spriteId='$id']")
    $label = 'default'
    $frames = @{}
    $labels = @{}
    $frame = 1
    foreach ($tag in $node.subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $label = $tag.name; $labels[$label]=$frame }
        if ($tag.type -eq 'ShowFrameTag') { $frame++ }
        if ($tag.type -eq 'PlaceObject2Tag' -and $tag.name -eq 'anim' -and $tag.placeFlagHasCharacter -eq 'true') {
            $child = [int]$tag.characterId
            [void]$ids.Add($child)
            $frames[$label] = $child
        }
    }
    $animations[$name] = @{id=$id; states=$frames; labels=$labels}
}
foreach ($name in $links.Keys) {
    if ($name -match '^(tile_|conveyor_)') {
        $id = $links[$name]
        if ($xml.SelectSingleNode("//item[@spriteId='$id']")) { [void]$ids.Add($id) }
    }
}
$selected = ($ids | Sort-Object) -join ','
if (!(Test-Path "$out\frames")) {
    & $java -jar $ffdec -selectid $selected -format sprite:png -export sprite "$out\frames" 'games\toxic2.swf' | Out-Null
    & $java -jar $ffdec -selectid $selected -format sprite:svg -export sprite "$out\vectors" 'games\toxic2.swf' | Out-Null
}
Add-Type -AssemblyName System.Drawing
$atlas = [System.Drawing.Bitmap]::new(8192,8192)
$g = [System.Drawing.Graphics]::FromImage($atlas)
$g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
$entries = @{}
$hashes = @{}
$px=1; $py=1; $rh=0
function Add-Image([string]$key,[string]$path,[double]$ox=0,[double]$oy=0) {
    $hash = (Get-FileHash $path -Algorithm SHA256).Hash
    if ($script:hashes.ContainsKey($hash)) {
        $rect = $script:hashes[$hash]
        $script:entries[$key] = @($rect[0],$rect[1],$rect[2],$rect[3],$ox,$oy)
        return
    }
    $im = [System.Drawing.Bitmap]::new([string](Resolve-Path $path).Path)
    if ($script:px + $im.Width + 1 -gt 8192) { $script:px=1; $script:py+=$script:rh+2; $script:rh=0 }
    if ($script:py + $im.Height -gt 8192) { throw 'Atlas overflow' }
    $script:g.DrawImageUnscaled($im,$script:px,$script:py)
    $script:entries[$key] = @($script:px,$script:py,$im.Width,$im.Height,$ox,$oy)
    $script:hashes[$hash] = $script:entries[$key]
    $script:px += $im.Width+2
    $script:rh = [Math]::Max($script:rh,$im.Height)
    $im.Dispose()
}
foreach ($name in ($links.Keys | Sort-Object)) {
    $id = $links[$name]
    $file = Get-ChildItem "$out\original\images\$id*.png" | Where-Object {$_.BaseName -eq "$id" -or $_.BaseName.StartsWith("${id}_")} | Select-Object -First 1
    if ($file) { Add-Image $name $file.FullName }
}
foreach ($dir in (Get-ChildItem "$out\frames" -Directory)) {
    $id = [int]([regex]::Match($dir.Name,'DefineSprite_(\d+)').Groups[1].Value)
    foreach ($file in (Get-ChildItem $dir.FullName -Filter '*.png' | Sort-Object {[int]$_.BaseName})) {
        $svg = Join-Path "$out\vectors" ($dir.Name + '\' + $file.BaseName + '.svg')
        $ox=0; $oy=0
        if (Test-Path $svg) {
            $s = Get-Content $svg -Raw
            $m = [regex]::Match($s,'<g transform="matrix\([^,]+,[^,]+,[^,]+,[^,]+, ([^,]+), ([^)]+)\)')
            if ($m.Success) { $ox=-[double]$m.Groups[1].Value; $oy=-[double]$m.Groups[2].Value }
        }
        Add-Image "sprite/$id/$($file.BaseName)" $file.FullName $ox $oy
    }
}
$g.Dispose()
$atlas.Save((Join-Path (Get-Location) "$out\atlas.png"),[System.Drawing.Imaging.ImageFormat]::Png)
$atlas.Dispose()
@{images=$entries; animations=$animations; links=$links; source='games/toxic2.swf; FFDec 26.6.0; 30 fps'} | ConvertTo-Json -Depth 10 -Compress | Set-Content "$out\art.json"
Remove-Item "$out\frames","$out\vectors" -Recurse -Force
Write-Output "Extracted $($entries.Count) original images/animation frames."
& "$PSScriptRoot\repair-assets.ps1" -Tools $Tools
& "$PSScriptRoot\restore-presentation.ps1" -Tools $Tools
& "$PSScriptRoot\restore-digger.ps1" -Tools $Tools
