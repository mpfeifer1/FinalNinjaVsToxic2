param([Parameter(Mandatory=$true)][string]$Tools)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
Set-Location $root
$out = 'rust\assets\toxic2'
$java = Join-Path $Tools 'java\jdk-21.0.13.1+2-jre\bin\java.exe'
$ffdec = Join-Path $Tools 'ffdec\ffdec.jar'
[xml]$xml = Get-Content "$out\original\timeline.xml" -Raw
$metadata = Get-Content "$out\art.json" -Raw | ConvertFrom-Json -AsHashtable
# FFDec frame export advances children with the parent frame number. Export the
# stopped selector's children separately so their clocks remain independent.
$fuse = $xml.SelectSingleNode("//item[@spriteId='1261']").CloneNode($true)
$fuse.spriteId = '30000'
$fuse.frameCount = '101'
$frame = 1
foreach ($tag in @($fuse.subTags.item)) {
    if ($frame -gt 101 -or $tag.type -eq 'DoActionTag' -or
        ($tag.type -eq 'PlaceObject2Tag' -and $tag.depth -eq '1')) {
        [void]$fuse.subTags.RemoveChild($tag)
    }
    if ($tag.type -eq 'ShowFrameTag') { $frame++ }
}
$normal = $xml.SelectSingleNode("//item[@spriteId='1260']").CloneNode($true)
$normal.spriteId = '30001'
$normal.frameCount = '1'
$shown = $false
foreach ($tag in @($normal.subTags.item)) {
    if ($shown -or $tag.type -in @('DoActionTag','FrameLabelTag')) {
        [void]$normal.subTags.RemoveChild($tag)
    }
    if ($tag.type -eq 'ShowFrameTag') { $shown = $true }
}
$tags = $xml.DocumentElement.tags
$zapper = $xml.SelectSingleNode("//item[@spriteId='2382']").CloneNode($true)
$zapper.spriteId = '30002'
foreach ($tag in @($zapper.subTags.item)) {
    if ($tag.name -eq 'zapper_clip') { [void]$zapper.subTags.RemoveChild($tag) }
}
[void]$tags.InsertBefore($zapper, $tags.FirstChild)
[void]$tags.InsertBefore($fuse, $tags.FirstChild)
[void]$tags.InsertBefore($normal, $tags.FirstChild)
$work = "$out\digger-work"
New-Item $work -ItemType Directory -Force | Out-Null
[System.IO.File]::WriteAllText((Join-Path (Get-Location) "$work\timeline.xml"), $xml.OuterXml, [System.Text.UTF8Encoding]::new($false))
& $java -jar $ffdec -xml2swf "$work\timeline.xml" "$work\render.swf" | Out-Null
if ($LASTEXITCODE) { throw 'Digger XML conversion failed' }
if (!(Test-Path "$work\render.swf") -or (Get-Item "$work\render.swf").Length -lt 1000000) { throw 'Invalid derived digger SWF' }
$ids = '581,957,976,994,996,998,1000,1250,1253,1256,1259,1627,2381,30000,30001,30002'
& $java -jar $ffdec -selectid $ids -format sprite:png -export sprite "$work\png" "$work\render.swf" | Out-Null
if ($LASTEXITCODE) { throw 'Digger PNG export failed' }
& $java -jar $ffdec -selectid $ids -format sprite:svg -export sprite "$work\svg" "$work\render.swf" | Out-Null
if ($LASTEXITCODE) { throw 'Digger SVG export failed' }
Add-Type -AssemblyName System.Drawing
$atlas = [System.Drawing.Bitmap]::new([string](Resolve-Path "$out\atlas.png").Path)
$copy = [System.Drawing.Bitmap]::new($atlas.Width, $atlas.Height)
$g = [System.Drawing.Graphics]::FromImage($copy)
$g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
$g.DrawImageUnscaled($atlas, 0, 0)
$atlas.Dispose()
foreach ($key in @($metadata.images.Keys)) {
    if ($key -match '^sprite/(581|957|976|994|996|998|1000|1250|1253|1256|1259|1627|2381|30000|30001|30002)/') { $metadata.images.Remove($key) }
}
$px = 1
$py = 2 + [int](($metadata.images.Values | ForEach-Object { $_[1]+$_[3] } | Measure-Object -Maximum).Maximum)
$rh = 0
foreach ($dir in Get-ChildItem "$work\png" -Directory | Sort-Object Name) {
    $id = [int]([regex]::Match($dir.Name, 'DefineSprite_(\d+)').Groups[1].Value)
    foreach ($file in Get-ChildItem $dir.FullName -Filter '*.png' | Sort-Object { [int]$_.BaseName }) {
        $im = [System.Drawing.Bitmap]::new($file.FullName)
        if ($px+$im.Width+1 -gt $copy.Width) { $px=1; $py+=$rh+2; $rh=0 }
        if ($py+$im.Height -gt $copy.Height) { throw 'Digger atlas overflow' }
        $svg = Get-Content "$work\svg\$($dir.Name)\$($file.BaseName).svg" -Raw
        $m = [regex]::Match($svg, '<g transform="matrix\([^,]+,[^,]+,[^,]+,[^,]+, ([^,]+), ([^)]+)\)')
        if (!$m.Success) { throw "No raster registration for $id/$($file.BaseName)" }
        $g.DrawImageUnscaled($im, $px, $py)
        $metadata.images["sprite/$id/$($file.BaseName)"] = @($px,$py,$im.Width,$im.Height,-[double]$m.Groups[1].Value,-[double]$m.Groups[2].Value)
        $px+=$im.Width+2
        $rh=[Math]::Max($rh,$im.Height)
        $im.Dispose()
    }
}
$g.Dispose()
$copy.Save((Join-Path (Get-Location) "$out\atlas.png"),[System.Drawing.Imaging.ImageFormat]::Png)
$copy.Dispose()
$metadata.animations.digger_shell = @{
    id=30001; states=@{normal=30001; up=1250; down=1253; left=1256; right=1259}
    labels=@{}; registration=@{default=@(0,0,1,1)}
}
$metadata.animations.digger_fuse = @{
    id=30000; states=@{default=30000}; labels=@{}; registration=@{default=@(0,0,1,1)}
}
foreach ($part in @(@('zapper_base',30002),@('zapper_head',2381))) {
    $metadata.animations[$part[0]] = @{
        id=$part[1]; states=@{default=$part[1]}; labels=@{}
        registration=@{default=@(0,0,1,1)}
    }
}
foreach ($id in 231..236) {
    $name = "conveyor_$id"
    $outer = $xml.SelectSingleNode("//item[@spriteId='$($metadata.links[$name])']")
    $anim = $outer.subTags.item | Where-Object name -eq 'anim'
    $metadata.animations[$name] = @{
        id=[int]$outer.spriteId; states=@{default=[int]$anim.characterId}; labels=@{}
        registration=@{default=@(([double]$anim.matrix.translateX/20),([double]$anim.matrix.translateY/20),1,1)}
    }
}
$laser = $xml.SelectSingleNode("//item[@spriteId='$($metadata.links.laser)']")
foreach ($part in @(@('laser_head','laser_head'),@('laser_spark','spark_clip'))) {
    $entry = $laser.subTags.item | Where-Object name -eq $part[1]
    $metadata.animations[$part[0]] = @{
        id=[int]$entry.characterId; states=@{default=[int]$entry.characterId}; labels=@{}
        registration=@{default=@(([double]$entry.matrix.translateX/20),([double]$entry.matrix.translateY/20),1,1)}
    }
}
$metadata | ConvertTo-Json -Depth 30 -Compress | Set-Content "$out\art.json"
Remove-Item $work -Recurse -Force
Write-Output 'Restored digger selector/blink/fuse layers, six conveyor loops, laser head/spark and zapper layers.'
