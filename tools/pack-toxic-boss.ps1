param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference = 'Stop'
& node (Join-Path $PSScriptRoot 'pack-toxic-boss.mjs') $WorkDirectory
if ($LASTEXITCODE -ne 0) { throw 'Boss atlas packing failed' }
& node (Join-Path $PSScriptRoot 'integrate-toxic-boss.mjs')
if ($LASTEXITCODE -ne 0) { throw 'Boss atlas integration failed' }
