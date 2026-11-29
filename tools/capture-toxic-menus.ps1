param(
    [string]$Executable = (Join-Path $PSScriptRoot '..\rust\target\release\toxic2.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '..\rust\toxic2\captures\menus')
)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$Executable=[IO.Path]::GetFullPath($Executable)
$OutputDirectory=[IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force $OutputDirectory|Out-Null
$captures=@(
    @('title','menu-title',60),@('map','menu-map',60),@('secrets','menu-secrets',60),
    @('help-start','menu-help',45),@('help-middle','menu-help',280),@('help-end','menu-help',500),
    @('options','menu-options',60),@('pause','menu-pause',60),@('game-over','menu-dead',60),
    @('complete','menu-complete',60),@('found-secret','menu-found-secret',60),
    @('secret-complete','menu-secret-complete',60),@('final','menu-final',60),
    @('confirm-game','menu-confirm-game',60),@('confirm-cells','menu-confirm-cells',60),
    @('credits','menu-credits',60),@('scores','menu-scores',60),
    @('complete-map-60','menu-complete-hover-map',60),@('complete-map-61','menu-complete-hover-map',61),
    @('complete-next-60','menu-complete-hover-next',60),@('complete-next-61','menu-complete-hover-next',61),
    @('complete-pressed','menu-complete-pressed',60)
)
foreach ($capture in $captures) {
    $name=$capture[0];$scene=$capture[1];$frames=$capture[2]
    $png=Join-Path $OutputDirectory "$name.png"
    $out=Join-Path $OutputDirectory "$name.log";$err=Join-Path $OutputDirectory "$name.err"
    $process=Start-Process -FilePath $Executable -ArgumentList @('--smoke-test',"$frames",'--smoke-scene',$scene,'--screenshot',"`"$png`"") -WorkingDirectory $repo -RedirectStandardOutput $out -RedirectStandardError $err -PassThru
    if (-not $process.WaitForExit(30000)) { $process.Kill($true);throw "$name exceeded 30 seconds" }
    if ($process.ExitCode -ne 0 -or -not (Test-Path $png)) { throw "$name failed: $(Get-Content $err -Raw)" }
    if ((Get-Content $err -Raw) -match 'native menus') {throw "$name accidentally used the interim fallback"}
    Write-Host "Captured $name ($frames bounded frames)"
}
foreach ($button in @('map','next')) {
    $a=(Get-FileHash (Join-Path $OutputDirectory "complete-$button-60.png")).Hash
    $b=(Get-FileHash (Join-Path $OutputDirectory "complete-$button-61.png")).Hash
    if ($a -ne $b) { throw "Stationary completion $button pointer changed its rendered state" }
}
Write-Host "All $($captures.Count) original-menu captures passed; stationary button images are identical across ticks."
