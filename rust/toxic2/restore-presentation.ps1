param([Parameter(Mandatory=$true)][string]$Tools)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot)
Set-Location $root
$out='rust\assets\toxic2'
$java=Join-Path $Tools 'java\jdk-21.0.13.1+2-jre\bin\java.exe'
$ffdec=Join-Path $Tools 'ffdec\ffdec.jar'
[xml]$xml=Get-Content "$out\original\timeline.xml" -Raw
$metadata=Get-Content "$out\art.json" -Raw | ConvertFrom-Json -AsHashtable
New-Item "$out\fonts","$out\ui" -ItemType Directory -Force | Out-Null
& $java -jar $ffdec -export font "$out\fonts" 'games\toxic2.swf' | Out-Null
# Toxic.as hides its component bounding box and constructs letters at runtime.
$component=$xml.SelectSingleNode("//item[@spriteId='364']")
@($component.subTags.item | Where-Object type -eq 'PlaceObject2Tag') | ForEach-Object {[void]$component.subTags.RemoveChild($_)}
[System.IO.File]::WriteAllText((Join-Path (Get-Location) "$out\presentation-work.xml"),$xml.OuterXml,[System.Text.UTF8Encoding]::new($false))
& $java -jar $ffdec -xml2swf "$out\presentation-work.xml" "$out\presentation-work.swf" | Out-Null
$glyphNames=@($metadata.links.Keys | Where-Object {$_ -like 'char_*'} | Sort-Object)
$transportId=$metadata.animations.player.states.end_right
$ids=@(2140,2303,$transportId)+@($glyphNames | ForEach-Object {$metadata.links[$_]})
$selected=$ids -join ','
& $java -jar $ffdec -selectid $selected -format sprite:png -export sprite "$out\presentation-png" "$out\presentation-work.swf" | Out-Null
& $java -jar $ffdec -selectid $selected -format sprite:svg -export sprite "$out\presentation-svg" "$out\presentation-work.swf" | Out-Null
function Bounds([string]$path) {
    $s=Get-Content $path -Raw
    $m=[regex]::Match($s,'<g transform="matrix\([^,]+,[^,]+,[^,]+,[^,]+, ([^,]+), ([^)]+)\)')
    $w=[double]([regex]::Match($s,'\bwidth="([\d.]+)px"').Groups[1].Value)
    $h=[double]([regex]::Match($s,'\bheight="([\d.]+)px"').Groups[1].Value)
    return @{origin=@(-[double]$m.Groups[1].Value,-[double]$m.Groups[2].Value);width=$w;height=$h}
}
Add-Type -AssemblyName System.Drawing
$atlas=[System.Drawing.Bitmap]::new(1024,256)
$graphics=[System.Drawing.Graphics]::FromImage($atlas)
$graphics.CompositingMode=[System.Drawing.Drawing2D.CompositingMode]::SourceCopy
$glyphs=@{}; $px=0; $py=0; $rh=0
New-Item "$out\fonts\source" -ItemType Directory -Force | Out-Null
foreach($name in $glyphNames) {
    $id=$metadata.links[$name]
    $png="$out\presentation-png\DefineSprite_${id}_${name}\1.png"
    $svg="$out\presentation-svg\DefineSprite_${id}_${name}\1.svg"
    $bounds=Bounds $svg
    $im=[System.Drawing.Bitmap]::new([string](Resolve-Path $png).Path)
    if($px+$im.Width -gt 1024){$px=0;$py+=$rh+1;$rh=0}
    $graphics.DrawImageUnscaled($im,$px,$py)
    $kerning=$xml.SelectSingleNode("//item[@spriteId='$id']/subTags/item[@name='kerning']")
    $advance=$bounds.width
    if($kerning){$advance=[double]$kerning.matrix.translateX/20}
    $glyphs[$name]=@{id=$id;rect=@($px,$py,$im.Width,$im.Height,$bounds.origin[0],$bounds.origin[1]);advance=$advance;width=$bounds.width}
    Copy-Item $svg "$out\fonts\source\$name.svg" -Force
    $px+=$im.Width+1;$rh=[Math]::Max($rh,$im.Height);$im.Dispose()
}
$graphics.Dispose();$atlas.Save((Join-Path (Get-Location) "$out\fonts\toxic.png"),[System.Drawing.Imaging.ImageFormat]::Png);$atlas.Dispose()
$images=@{}
function Add-Ui([string]$name,[int]$id,[int]$frame) {
    $safe=$name.Replace('/','_')
    $b=Bounds "$out\presentation-svg\DefineSprite_$id\$frame.svg"
    Copy-Item "$out\presentation-png\DefineSprite_$id\$frame.png" "$out\ui\$safe.png" -Force
    $script:images[$name]=@{file="ui/$safe.png";origin=$b.origin}
}
$variants=@(@('level_complete',22,34),@('level_complete_found_secret',35,55),@('secret_level_complete',56,71),@('game_complete',72,86))
$panels=@{}
foreach($variant in $variants) {
    $name=$variant[0];$first=[int]$variant[1];$last=[int]$variant[2]
    $panels[$name]=$last-$first+1
    foreach($frame in $first..$last){Add-Ui "$name/$($frame-$first)" 2140 $frame}
}
Add-Ui 'info_green' 2303 1
Add-Ui 'info_red' 2303 10
New-Item "$out\original\registration" -ItemType Directory -Force | Out-Null
Copy-Item "$out\presentation-png\DefineSprite_$transportId\1.png" "$out\original\registration\$transportId.png" -Force
# FFDec uses a different global morph bound for this PNG than for its SVG.
# Recover the raster's origin by matching the original first-frame bitmap.
$shapeId=$xml.SelectSingleNode("//item[@spriteId='$transportId']/subTags/item[@depth='1' and @placeFlagHasCharacter='true']").characterId
$shape=$xml.SelectSingleNode("//item[@shapeId='$shapeId']")
$fill=$shape.shapes.fillStyles.fillStyles.item | Where-Object {$_.bitmapId -and $_.bitmapId -ne '65535'} | Select-Object -First 1
$bitmapId=$fill.bitmapId
$bitmapFile=Get-ChildItem "$out\original\images\$bitmapId*.png" | Where-Object {$_.BaseName -eq $bitmapId -or $_.BaseName.StartsWith("${bitmapId}_")} | Select-Object -First 1
$bitmap=[System.Drawing.Bitmap]::new($bitmapFile.FullName)
$raster=[System.Drawing.Bitmap]::new([string](Resolve-Path "$out\original\registration\$transportId.png").Path)
$samples=@()
for($y=4;$y-lt$bitmap.Height;$y+=8){for($x=4;$x-lt$bitmap.Width;$x+=8){$pixel=$bitmap.GetPixel($x,$y);if($pixel.A-gt240){$samples+=,@($x,$y,$pixel.ToArgb())}}}
$match=$null
for($y=0;$y-le$raster.Height-$bitmap.Height -and !$match;$y++){for($x=0;$x-le$raster.Width-$bitmap.Width;$x++){
    $same=$true
    foreach($sample in $samples){if($raster.GetPixel($x+$sample[0],$y+$sample[1]).ToArgb()-ne$sample[2]){$same=$false;break}}
    if($same){$match=@($x,$y);break}
}}
if(!$match){throw 'Cannot register original warp bitmap against its exported frame'}
$origin=@(([double]$fill.bitmapMatrix.translateX/20-$match[0]),([double]$fill.bitmapMatrix.translateY/20-$match[1]))
foreach($key in @($metadata.images.Keys | Where-Object {$_ -like "sprite/$transportId/*"})){$metadata.images[$key][4]=$origin[0];$metadata.images[$key][5]=$origin[1]}
$bitmap.Dispose();$raster.Dispose()
function Motion([int]$id,[string]$instance) {
    $points=@();$point=@(0.0,0.0)
    $depth=$xml.SelectSingleNode("//item[@spriteId='$id']/subTags/item[@name='$instance']").depth
    foreach($tag in $xml.SelectSingleNode("//item[@spriteId='$id']").subTags.item){
        if($tag.type -eq 'PlaceObject2Tag' -and $tag.depth -eq $depth -and $tag.placeFlagHasMatrix -eq 'true'){$point=@(([double]$tag.matrix.translateX/20),([double]$tag.matrix.translateY/20))}
        if($tag.type -eq 'ShowFrameTag'){$points+=,@($point[0],$point[1])}
    }
    return ,$points
}
$tf=$xml.SelectSingleNode("//item[@characterID='2290']")
$font=$xml.SelectSingleNode("//item[@fontID='$($tf.fontId)' and @type='DefineFont3Tag']")
$bodySize=[double]$tf.fontHeight/20
$metadata.presentation=@{
    body_font='fonts/24_FFF Idea_8pt_st.ttf';body_font_id=24;body_size=$bodySize;
    body_line_height=(([double]$font.fontAscent+[double]$font.fontDescent+[double]$font.fontLeading)/20480*$bodySize);
    info_color=@([int]$tf.textColor.red,[int]$tf.textColor.green,[int]$tf.textColor.blue,[int]$tf.textColor.alpha);
    glyphs=$glyphs; glyph_atlas='fonts/toxic.png'; images=$images;panels=$panels;
    transport_frames=[int]$xml.SelectSingleNode("//item[@spriteId='2120']").frameCount;
    popup_motion=(Motion 2141 'clip');info_motion=(Motion 2304 'clip');
    info_width=(([double]$tf.bounds.Xmax-[double]$tf.bounds.Xmin)/20-4)
}
$metadata | ConvertTo-Json -Depth 30 -Compress | Set-Content "$out\art.json"
Remove-Item "$out\presentation-work.xml","$out\presentation-work.swf","$out\presentation-png","$out\presentation-svg" -Recurse -Force
if(Test-Path "$out\ui-export"){Remove-Item "$out\ui-export" -Recurse -Force}
if(Test-Path "$out\font-export"){Remove-Item "$out\font-export" -Recurse -Force}
Write-Output 'Recovered original Toxic sprite font, FFF fonts, completion panels and timeline presentation metadata.'
