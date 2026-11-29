param(
    [string]$Executable = (Join-Path $PSScriptRoot '..\rust\target\debug\final-ninja.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '..\rust\ui-captures\finalninja')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$Executable = (Resolve-Path $Executable).Path
New-Item -ItemType Directory -Force $OutputDirectory | Out-Null
$OutputDirectory = (Resolve-Path $OutputDirectory).Path
$cases = @(
    @{ name='title-idle'; screen='title'; tick=80 }
    @{ name='title-play-hover'; screen='title'; tick=80; pointer='54,370' }
    @{ name='title-sound-on'; screen='title'; tick=80; sound=$true }
    @{ name='offline-notice'; screen='title'; tick=80; notice=$true }
    @{ name='intro-start'; screen='intro'; tick=0 }
    @{ name='intro-middle'; screen='intro'; tick=36 }
    @{ name='intro-end'; screen='intro'; tick=72 }
    @{ name='select-locked'; screen='select'; tick=0; unlocked=1 }
    @{ name='select-unlocked'; screen='select'; tick=0; unlocked=20; pointer='66,208' }
    @{ name='pause-entering'; screen='paused'; tick=3 }
    @{ name='pause-settled'; screen='paused'; tick=12 }
    @{ name='game-help'; screen='game-help'; tick=30; page=3 }
    @{ name='complete'; screen='complete'; tick=90 }
    @{ name='death'; screen='dead'; tick=20 }
    @{ name='final'; screen='final'; tick=90 }
    @{ name='credits'; screen='credits'; tick=0 }
    @{ name='scores-offline'; screen='scores'; tick=0 }
    @{ name='ending'; screen='ending'; tick=765 }
)
foreach ($page in 1..6) { $cases += @{ name="help-$page"; screen='help'; tick=30; page=$page } }
$hashes = @{}
foreach ($case in $cases) {
    $png = Join-Path $OutputDirectory "$($case.name).png"
    $arguments = @('--smoke-test', '3', '--menu-screen', $case.screen, '--menu-tick', $case.tick,
        '--menu-score', '3500', '--menu-pointer', '-10,-10', '--screenshot', "`"$png`"")
    if ($case.pointer) { $arguments += @('--menu-pointer', $case.pointer) }
    if ($case.page) { $arguments += @('--menu-page', $case.page) }
    if ($case.unlocked) { $arguments += @('--menu-unlocked', $case.unlocked) }
    if ($case.sound) { $arguments += '--menu-sound-on' }
    if ($case.notice) { $arguments += '--menu-notice' }
    $process = Start-Process $Executable -ArgumentList $arguments -PassThru `
        -RedirectStandardOutput "$OutputDirectory\$($case.name).log" `
        -RedirectStandardError "$OutputDirectory\$($case.name).error.log"
    if (-not $process.WaitForExit(20000)) {
        Stop-Process -Id $process.Id
        throw "Framebuffer capture timed out: $($case.name)"
    }
    if ($process.ExitCode -ne 0 -or -not (Test-Path $png)) {
        throw "Framebuffer capture failed: $($case.name). See $OutputDirectory."
    }
    $image = [Drawing.Bitmap]::new($png)
    if ($image.Width -ne 1100 -or $image.Height -ne 800) { throw "Wrong framebuffer size: $png" }
    $colors = [Collections.Generic.HashSet[int]]::new()
    for ($y=0; $y -lt 800; $y+=17) {
        for ($x=0; $x -lt 1100; $x+=17) { [void]$colors.Add($image.GetPixel($x,$y).ToArgb()) }
    }
    $image.Dispose()
    if ($colors.Count -lt 2) { throw "Blank/incomplete framebuffer: $png" }
    $hashes[$case.name] = (Get-FileHash $png -Algorithm SHA256).Hash
}
foreach ($pair in @(
    @('title-idle','title-play-hover'), @('intro-start','intro-middle'),
    @('title-idle','title-sound-on'), @('title-idle','offline-notice'),
    @('intro-middle','intro-end'), @('select-locked','select-unlocked'),
    @('pause-entering','pause-settled')
)) {
    if ($hashes[$pair[0]] -eq $hashes[$pair[1]]) { throw "Missing UI state difference: $($pair -join ', ')" }
}
function Assert-OriginalColor([string]$Name, [Drawing.Rectangle]$Region, [int]$Rgb) {
    $image = [Drawing.Bitmap]::new((Join-Path $OutputDirectory "$Name.png"))
    $count = 0
    for ($y=$Region.Top; $y -lt $Region.Bottom; $y+=2) {
        for ($x=$Region.Left; $x -lt $Region.Right; $x+=2) {
            if (($image.GetPixel($x,$y).ToArgb() -band 0xffffff) -eq $Rgb) { $count++ }
        }
    }
    $image.Dispose()
    if ($count -lt 10) { throw "Missing original UI palette/state in $Name" }
}
Assert-OriginalColor 'title-idle' ([Drawing.Rectangle]::new(30,710,200,60)) 4485631
Assert-OriginalColor 'title-play-hover' ([Drawing.Rectangle]::new(30,710,200,60)) 16580718
Assert-OriginalColor 'select-unlocked' ([Drawing.Rectangle]::new(80,380,100,70)) 16580718
$helpHashes = @(1..6 | ForEach-Object { $hashes["help-$_"] } | Select-Object -Unique)
if ($helpHashes.Count -ne 6) { throw 'Instruction pages did not produce six distinct framebuffers.' }
$idle = [Drawing.Bitmap]::new((Join-Path $OutputDirectory 'title-idle.png'))
$notice = [Drawing.Bitmap]::new((Join-Path $OutputDirectory 'offline-notice.png'))
$noticeBounds = [Drawing.Rectangle]::new(302,84,498,112)
try {
    for ($y=0; $y -lt 800; $y+=2) {
        for ($x=0; $x -lt 1100; $x+=2) {
            if (-not $noticeBounds.Contains($x,$y) -and $idle.GetPixel($x,$y) -ne $notice.GetPixel($x,$y)) {
                throw "Offline notice escaped the original MsgPanel bounds at $x,$y."
            }
        }
    }
} finally {
    $idle.Dispose()
    $notice.Dispose()
}
$hashes | ConvertTo-Json | Set-Content "$OutputDirectory\sha256.json" -Encoding utf8NoBOM
Write-Host "Verified $($cases.Count) bounded 1100x800 framebuffer captures: $OutputDirectory"
