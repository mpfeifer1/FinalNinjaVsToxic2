param(
    [Parameter(Mandatory)][string]$JavaExe,
    [Parameter(Mandatory)][string]$FfdecJar,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'toxic-mother-work')
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$WorkDirectory = [IO.Path]::GetFullPath($WorkDirectory)
New-Item -ItemType Directory -Force $WorkDirectory | Out-Null
$sourceXml = Join-Path $PSScriptRoot 'toxic-boss-work\source.xml'
if (-not (Test-Path $sourceXml)) {
    & $JavaExe '-Djava.awt.headless=true' -jar $FfdecJar -swf2xml "$repo\games\toxic2.swf" "$WorkDirectory\source.xml"
    $sourceXml = "$WorkDirectory\source.xml"
}
# Share the existing display-list freezer, not the common atlas or its jobs.
$helper = Get-Content "$PSScriptRoot\export-toxic-boss.ps1" -Raw
$begin = $helper.IndexOf('[xml]$xml')
$end = $helper.IndexOf('$jobs = ')
$helper = $helper.Substring($begin, $end - $begin).Replace('"$WorkDirectory\source.xml"', '$sourceXml')
$helper = $helper.Replace('(@(546,547,548) + @(616..638))', '(@(559,567,582,587,842) + @(641..842))')
Invoke-Expression $helper
$childTime = ${function:Get-ChildTime}
function Get-ChildTime([int]$Id, [int]$Age, [int]$StateFrame) {
    if ($script:holdLaser -and $Id -eq 835) { return @(30,$Age,$true) }
    & $childTime $Id $Age $StateFrame
}
function Invoke-Ffdec([string[]]$Arguments, [string]$Log) {
    & $JavaExe -Xmx4g '-Djava.awt.headless=true' -jar $FfdecJar @Arguments *> "$WorkDirectory\$Log.log"
    if ($LASTEXITCODE -ne 0) { throw "FFDec failed: $WorkDirectory\$Log.log" }
}
$jobs = [Collections.Generic.List[object]]::new()
$labels = Get-Labels 840
foreach ($spec in @(
    @('pre',840,$labels.pre,135), @('doorwait',840,$labels.doorwait,135),
    @('start',840,$labels.start,60), @('grow',840,$labels.grow,45),
    @('wait',840,$labels.wait,135), @('pulse',840,$labels.pulse,149),
    @('laser',840,$labels.laser,40), @('fire',840,$labels.fire,186),
    @('growback',840,$labels.growback,135), @('die',840,$labels.die,48),
    @('regrowth',842,10,45), @('heart',567,1,1),
    @('missile',587,1,1), @('debris1',559,1,1), @('debris2',559,2,1),
    @('debris3',559,3,1), @('debris4',559,4,1), @('debris5',559,5,1)
)) {
    $name,$id,$frame,$count = $spec
    $ids = for ($age=0; $age -lt $count; $age++) { Freeze $id $frame $age $true 0 }
    $jobs.Add(@{name=$name; ids=@($ids); count=$count})
    Write-Host "Snapshot mother/$name ($count frames)"
}
$script:holdLaser = $true
$snapshotCache.Clear()
$ids = for ($age=29; $age -lt 164; $age++) { Freeze 840 $labels.laser $age $true 0 }
$jobs.Add(@{name='laser_hold';ids=@($ids);count=135})
$script:holdLaser = $false
# Flash hitTest(shapeFlag=true) includes alpha-zero shapes. Render that invisible
# head proxy opaquely into the mask-only frame; it is never drawn by the game.
$head = $sprites[2661].subTags.item | Where-Object type -like 'PlaceObject*' | Select-Object -First 1
$head.colorTransform.SetAttribute('alphaMultTerm','256')
$id = Freeze 2661 1 0 $true 0
$jobs.Add(@{name='head_mask';ids=@($id);count=1})
[IO.File]::WriteAllText("$WorkDirectory\mother.xml", $xml.OuterXml, [Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf', "$WorkDirectory\mother.xml", "$WorkDirectory\mother.swf") 'swf'
$selection = (@($jobs | ForEach-Object ids | Sort-Object -Unique |
    Where-Object { -not (Test-Path "$WorkDirectory\png\DefineSprite_$_\1.png") }) -join ',')
if ($selection) {
Invoke-Ffdec @('-onerror','abort','-selectid',$selection,'-format','sprite:png','-export','sprite',"$WorkDirectory\png","$WorkDirectory\mother.swf") 'png'
Invoke-Ffdec @('-onerror','abort','-selectid',$selection,'-format','sprite:svg','-export','sprite',"$WorkDirectory\svg","$WorkDirectory\mother.swf") 'svg'
}
Invoke-Ffdec @('-onerror','abort','-selectid','1469,588,432,436','-format','image:png','-export','image',"$WorkDirectory\images","$repo\games\toxic2.swf") 'images'
$jobs.ToArray() | ConvertTo-Json -Depth 8 | Set-Content "$WorkDirectory\jobs.json" -Encoding utf8NoBOM
node "$PSScriptRoot\pack-toxic-mother.mjs" $WorkDirectory
