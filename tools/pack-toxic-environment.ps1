param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$assets=Join-Path $repo 'rust\assets\toxic2'
Add-Type -AssemblyName System.Drawing
$jobs=Get-Content "$WorkDirectory\jobs.json" -Raw|ConvertFrom-Json
$width=2048; $left=0; $top=0; $rowHeight=0
$composition=@{base_height=0;placements=[Collections.Generic.List[object]]::new()}
$manifest=[ordered]@{
    source='games/toxic2.swf'
    sha256=(Get-FileHash "$repo\games\toxic2.swf" -Algorithm SHA256).Hash.ToLowerInvariant()
    file='environment.png'
    animations=[ordered]@{}
}
foreach($job in $jobs) {
    $pattern="^DefineSprite_$($job.id)(_|$)"
    $png=Get-ChildItem "$WorkDirectory\png" -Directory|Where-Object Name -Match $pattern|Select-Object -First 1
    $svg=Get-ChildItem "$WorkDirectory\svg" -Directory|Where-Object Name -Match $pattern|Select-Object -First 1
    [xml]$vector=Get-Content (Join-Path $svg.FullName '1.svg') -Raw
    $group=$vector.DocumentElement.ChildNodes|Where-Object LocalName -eq 'g'|Select-Object -First 1
    if($group.transform -notmatch '^matrix\(([^)]+)\)'){throw "Missing environment registration: $($job.name)"}
    $matrix=$Matches[1].Split(',')|ForEach-Object{[double]::Parse($_.Trim(),[cultureinfo]::InvariantCulture)}
    $frames=[Collections.Generic.List[object]]::new()
    foreach($file in Get-ChildItem $png.FullName -Filter '*.png'|Sort-Object{[int]$_.BaseName}) {
        $image=[Drawing.Bitmap]::new($file.FullName)
        if($left+$image.Width -ge $width){$left=0;$top+=$rowHeight+1;$rowHeight=0}
        if($image.Width -gt $width){throw "Environment sprite too wide: $($job.name)"}
        $composition.placements.Add(@{file=$file.FullName;x=$left;y=$top})
        $frames.Add(@($left,$top,$image.Width,$image.Height,-$matrix[4],-$matrix[5]))
        $left+=$image.Width+1;$rowHeight=[Math]::Max($rowHeight,$image.Height)
        $image.Dispose()
    }
    if($frames.Count -ne $job.count){throw "Missing environment frames: $($job.name)"}
    $manifest.animations[$job.name]=@{source_id=$job.source_id;frames=$frames.ToArray()}
}
$height=1
while($height -lt $top+$rowHeight){$height*=2}
if($height -gt 16384){throw "Environment atlas too tall: $height"}
$blank=[Drawing.Bitmap]::new($width,$height)
$blank.Save("$WorkDirectory\blank.png",[Drawing.Imaging.ImageFormat]::Png)
$blank.Dispose()
$composition|ConvertTo-Json -Depth 6|Set-Content "$WorkDirectory\composition.json" -Encoding utf8NoBOM
& node (Join-Path $PSScriptRoot 'compose-toxic-atlas.mjs') "$WorkDirectory\blank.png" "$assets\environment.png" "$WorkDirectory\composition.json"
if($LASTEXITCODE -ne 0){throw 'Environment atlas composition failed'}
[IO.File]::WriteAllText("$assets\environment.json",(($manifest|ConvertTo-Json -Depth 12 -Compress) -replace "`r`n","`n")+"`n",[Text.UTF8Encoding]::new($false))
Write-Host "Packed original acid animations in ${width}x${height} environment atlas."
