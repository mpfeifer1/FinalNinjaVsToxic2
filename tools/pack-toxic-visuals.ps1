param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$assets=Join-Path $repo 'rust\assets\toxic2'
Add-Type -AssemblyName System.Drawing
$jobs=Get-Content "$WorkDirectory\jobs.json" -Raw|ConvertFrom-Json
$art=Get-Content "$assets\art.json" -Raw|ConvertFrom-Json -AsHashtable
if(Test-Path "$assets\visuals.json"){
    $previous=Get-Content "$assets\visuals.json" -Raw|ConvertFrom-Json -AsHashtable
    foreach($name in $previous.animations.Keys){
        $id=$previous.animations[$name].id
        [void]$art.animations.Remove($name)
        foreach($key in @($art.images.Keys|Where-Object{$_.StartsWith("sprite/$id/")})){ [void]$art.images.Remove($key) }
    }
}
$original=[Drawing.Bitmap]::new("$assets\atlas.png")
$width=$original.Width;$height=$original.Height
$original.Dispose()
$left=0;$top=1+($art.images.Values|ForEach-Object{[int]$_[1]+[int]$_[3]}|Measure-Object -Maximum).Maximum
$composition=@{base_height=$top;placements=[Collections.Generic.List[object]]::new()}
$rowHeight=0
$manifest=[ordered]@{
    source='games/toxic2.swf'
    sha256=(Get-FileHash "$repo\games\toxic2.swf" -Algorithm SHA256).Hash.ToLowerInvariant()
    fps=30
    numeric_advances=@{}
    hud=[ordered]@{health=@(365.5,379);bomb=@(12,382);cells=@(479,382);boss=@(178,12);pause=@(451.9,16.85)}
    animations=[ordered]@{}
}
[xml]$source=Get-Content "$WorkDirectory\source.xml" -Raw
$font=$source.swf.tags.item|Where-Object{$_.type -eq 'DefineFont3Tag' -and $_.fontID -eq 24}
for($i=0;$i -lt $font.codeTable.item.Count;$i++){
    $code=[int]$font.codeTable.item[$i]
    if($code -ge 48 -and $code -le 57){$manifest.numeric_advances[[string][char]$code]=[double]$font.fontAdvanceTable.item[$i] / 20480 * 8}
}
foreach($job in $jobs){
    $pattern="^DefineSprite_$($job.id)(_|$)"
    $png=Get-ChildItem "$WorkDirectory\png" -Directory|Where-Object Name -Match $pattern|Select-Object -First 1
    $svg=Get-ChildItem "$WorkDirectory\svg" -Directory|Where-Object Name -Match $pattern|Select-Object -First 1
    [xml]$vector=Get-Content (Join-Path $svg.FullName '1.svg') -Raw
    $group=$vector.DocumentElement.ChildNodes|Where-Object LocalName -eq 'g'|Select-Object -First 1
    $origin=@(0.0,0.0)
    if($group.transform -match '^matrix\(([^)]+)\)'){
        $matrix=$Matches[1].Split(',')|ForEach-Object{[double]::Parse($_.Trim(),[cultureinfo]::InvariantCulture)}
        $origin=@(-$matrix[4],-$matrix[5])
    }
    $files=@(Get-ChildItem $png.FullName -Filter '*.png'|Sort-Object{[int]$_.BaseName})
    if($files.Count -ne $job.count){throw "Wrong frame count for $($job.name)"}
    foreach($file in $files){
        $image=[Drawing.Bitmap]::new($file.FullName)
        if($left+$image.Width -ge $width){$left=0;$top+=$rowHeight+1;$rowHeight=0}
        if($top+$image.Height -gt $height){throw "Atlas overflow at $($job.name)"}
        $composition.placements.Add(@{file=$file.FullName;x=$left;y=$top})
        $art.images["sprite/$($job.id)/$($file.BaseName)"]=@($left,$top,$image.Width,$image.Height,$origin[0],$origin[1])
        $left+=$image.Width+1;$rowHeight=[Math]::Max($rowHeight,$image.Height)
        $image.Dispose()
    }
    $art.animations[$job.name]=@{id=$job.id;states=@{default=$job.id};labels=@{};registration=@{}}
    $manifest.animations[$job.name]=@{id=$job.id;source_id=$job.source_id;source_frame=$job.source_frame;frames=$job.count;origin=$origin;values=$job.values}
}
$composition|ConvertTo-Json -Depth 6|Set-Content "$WorkDirectory\composition.json" -Encoding utf8NoBOM
& node (Join-Path $PSScriptRoot 'compose-toxic-atlas.mjs') "$assets\atlas.png" "$WorkDirectory\atlas.png" "$WorkDirectory\composition.json"
if($LASTEXITCODE -ne 0){throw 'Atlas byte composition failed'}
Copy-Item "$WorkDirectory\atlas.png" "$assets\atlas.png" -Force
[IO.File]::WriteAllText("$assets\art.json",(($art|ConvertTo-Json -Depth 30 -Compress) -replace "`r`n","`n")+"`n",[Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText("$assets\visuals.json",(($manifest|ConvertTo-Json -Depth 12) -replace "`r`n","`n")+"`n",[Text.UTF8Encoding]::new($false))
Write-Host "Packed $($jobs.Count) original visual resources; atlas ends at $($top+$rowHeight)."
