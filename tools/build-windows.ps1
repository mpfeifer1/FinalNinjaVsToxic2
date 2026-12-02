param(
    [string]$Cargo = 'cargo',
    [switch]$SkipChecks
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location "$root\rust"
try {
    if (-not $SkipChecks) {
        & $Cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { throw 'Formatting check failed' }
        & $Cargo test --workspace --locked --quiet
        if ($LASTEXITCODE -ne 0) { throw 'Game tests failed' }
        & $Cargo clippy --workspace --all-targets --locked --quiet -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw 'Clippy failed' }
    }
    & $Cargo build --workspace --release --locked --quiet
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    $metadata = & $Cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot locate Cargo build outputs' }
    $dist = "$root\rust\dist"
    New-Item -ItemType Directory -Force -Path "$dist\assets" | Out-Null
    Copy-Item -LiteralPath "$($metadata.target_directory)\release\final-ninja.exe" -Destination "$dist\FinalNinja.exe"
    Copy-Item -LiteralPath "$($metadata.target_directory)\release\toxic2.exe" -Destination "$dist\Toxic2.exe"
    Copy-Item -LiteralPath "$($metadata.target_directory)\release\final-ninja-vs-toxic2.exe" -Destination "$dist\FinalNinjaVsToxic2.exe"
    foreach ($game in @('finalninja', 'toxic2', 'crossover')) {
        Copy-Item -LiteralPath "$root\rust\assets\$game" -Destination "$dist\assets" -Recurse -Force
    }
    Copy-Item -LiteralPath "$root\rust\README.txt" -Destination "$dist\README.txt"
    Write-Output "Playable crossover: $dist\FinalNinjaVsToxic2.exe"
    Write-Output "Standalone games: $dist\FinalNinja.exe and $dist\Toxic2.exe"
}
finally {
    Pop-Location
}
