param(
    [Parameter(Mandatory)][string]$JavaExe,
    [Parameter(Mandatory)][string]$FfdecJar,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'toxic-effects-work')
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$WorkDirectory = [IO.Path]::GetFullPath($WorkDirectory)
New-Item -ItemType Directory -Force $WorkDirectory | Out-Null
function Invoke-Ffdec([string[]]$Arguments, [string]$Log) {
    & $JavaExe -Xmx2g '-Djava.awt.headless=true' -jar $FfdecJar @Arguments *> "$WorkDirectory\$Log.log"
    if ($LASTEXITCODE -ne 0) { throw "FFDec failed: $WorkDirectory\$Log.log" }
}
$sourceXml = Join-Path $PSScriptRoot 'toxic-boss-work\source.xml'
if (-not (Test-Path $sourceXml)) {
    Invoke-Ffdec @('-swf2xml', "$repo\games\toxic2.swf", "$WorkDirectory\source.xml") 'xml'
    $sourceXml = "$WorkDirectory\source.xml"
}
$helper = Get-Content "$PSScriptRoot\export-toxic-boss.ps1" -Raw
$begin = $helper.IndexOf('[xml]$xml')
$end = $helper.IndexOf('$jobs = ')
$helper = $helper.Substring($begin, $end - $begin).Replace('"$WorkDirectory\source.xml"', '$sourceXml')
$helper = $helper.Replace('(@(546,547,548) + @(616..638))', '@(1322,1345,1346,1468)')
Invoke-Expression $helper
$jobs = [Collections.Generic.List[object]]::new()
foreach ($spec in @(@('drip_drip',1,24), @('drip_fall',10,1), @('drip_splash',20,20))) {
    $name,$frame,$count = $spec
    $ids = for ($age=0; $age -lt $count; $age++) { Freeze 1346 $frame $age $true 0 }
    $jobs.Add(@{name=$name;ids=@($ids);count=$count})
}
$count = [int]$sprites[1468].frameCount
$ids = for ($age=0; $age -lt $count; $age++) { Freeze 1468 ($age + 1) $age $false 0 }
$jobs.Add(@{name='explosion100';ids=@($ids);count=$count})
[IO.File]::WriteAllText("$WorkDirectory\effects.xml", $xml.OuterXml, [Text.UTF8Encoding]::new($false))
Invoke-Ffdec @('-xml2swf', "$WorkDirectory\effects.xml", "$WorkDirectory\effects.swf") 'swf'
$selection = (@($jobs | ForEach-Object ids | Sort-Object -Unique) -join ',')
Invoke-Ffdec @('-onerror','abort','-selectid',$selection,'-format','sprite:png','-export','sprite',"$WorkDirectory\png","$WorkDirectory\effects.swf") 'png'
Invoke-Ffdec @('-onerror','abort','-selectid',$selection,'-format','sprite:svg','-export','sprite',"$WorkDirectory\svg","$WorkDirectory\effects.swf") 'svg'
$jobs.ToArray() | ConvertTo-Json -Depth 8 | Set-Content "$WorkDirectory\jobs.json" -Encoding utf8NoBOM
node "$PSScriptRoot\pack-toxic-mother.mjs" $WorkDirectory effects 512
if ($LASTEXITCODE -ne 0) { throw 'Effects packing failed' }
node "$PSScriptRoot\integrate-toxic-boss.mjs" effects.json
if ($LASTEXITCODE -ne 0) { throw 'Effects integration failed' }
