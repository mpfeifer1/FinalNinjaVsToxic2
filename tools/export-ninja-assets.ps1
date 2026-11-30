param(
    [string]$JavaExe = $env:JAVA_EXE,
    [string]$FfdecJar = $env:FFDEC_JAR,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot 'ninja-art-work')
)
$ErrorActionPreference = 'Stop'
if (-not $JavaExe) { $JavaExe = (Get-Command java -ErrorAction Stop).Source }
if (-not (Test-Path -LiteralPath $FfdecJar)) { throw 'Set FFDEC_JAR to ffdec.jar.' }
$repo = Split-Path $PSScriptRoot -Parent
$game = Join-Path $repo 'decomps\finalninja\game'
$output = Join-Path $repo 'rust\assets\finalninja'
New-Item -ItemType Directory -Path $WorkDirectory, "$output\sprites", "$output\sounds" -Force | Out-Null

function Invoke-Ffdec([string[]]$Arguments, [string]$LogName) {
    & $JavaExe -Xmx2g '-Djava.awt.headless=true' -jar $FfdecJar @Arguments *> "$WorkDirectory\$LogName.log"
    if ($LASTEXITCODE -ne 0) { throw "FFDec failed. See $WorkDirectory\$LogName.log" }
}

$swf = Join-Path (Split-Path $game -Parent) 'game.swf'
Invoke-Ffdec @('-swf2xml', $swf, "$WorkDirectory\game.xml") 'xml'
[xml]$xml = Get-Content -LiteralPath "$WorkDirectory\game.xml" -Raw
$sprites = @{}
$sounds = @{}
foreach ($tag in $xml.swf.tags.item) {
    if ($tag.type -eq 'DefineSpriteTag') { $sprites[[int]$tag.spriteId] = $tag }
    if ($tag.type -eq 'DefineSoundTag') { $sounds[[int]$tag.soundId] = $tag }
}
$symbols = @{}
foreach ($line in Get-Content -LiteralPath "$game\symbolClass\symbols.csv") {
    if ($line -match '^(\d+);"([^"]+)"$') { $symbols[$Matches[2]] = [int]$Matches[1] }
}
$names = @($symbols.Keys | Where-Object {
    (-not $_.Contains('.') -or $_.StartsWith('com.nitrome.engine_specific.')) -and $sprites.ContainsKey($symbols[$_])
} | Sort-Object)
$animationLinks = @{}
$animationTransforms = @{}
$spriteLayers = @{}
foreach ($parent in @('PlayerMC', 'BladeManMC', 'GunManMC', 'BossMC', 'FinishMC')) {
    $animationLinks[$parent] = [ordered]@{}
    $label = if ($parent -eq 'FinishMC') { 'loop' } else { '' }
    $character = 0
    $matrix = $null
    $colorTransform = $false
    foreach ($tag in $sprites[$symbols[$parent]].subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $label = [string]$tag.name }
        if ($tag.type -like 'RemoveObject*' -and $tag.depth -eq '1') { $character = 0 }
        if ($tag.type -like 'PlaceObject*' -and $tag.depth -eq '1') {
            if ($tag.placeFlagMove -ne 'true') { $colorTransform = $false; $matrix = $null }
            if ($tag.placeFlagHasCharacter -eq 'true') { $character = [int]$tag.characterId }
            if ($tag.placeFlagHasMatrix -eq 'true') { $matrix = $tag.matrix }
            if ($tag.placeFlagHasColorTransform -eq 'true') { $colorTransform = $true }
        }
        if ($tag.type -eq 'ShowFrameTag' -and $label) {
            $scaleX = if ($matrix.hasScale -eq 'true') { [double]$matrix.scaleX } else { 1.0 }
            $scaleY = if ($matrix.hasScale -eq 'true') { [double]$matrix.scaleY } else { 1.0 }
            if ($sprites.ContainsKey($character) -and $matrix -and -not $colorTransform -and
                $matrix.hasRotate -eq 'false' -and [math]::Abs($scaleX) -eq 1.0 -and
                [math]::Abs($scaleY) -eq 1.0) {
                $name = "Native.$parent.$label"
                $symbols[$name] = $character
                $names += $name
                $animationLinks[$parent][$label] = $name
                $animationTransforms[$name] = @{
                    flip_x = $scaleX -lt 0; flip_y = $scaleY -lt 0
                    translate_x = [double]$matrix.translateX / 20
                    translate_y = [double]$matrix.translateY / 20
                }
            }
            $label = ''
        }
    }
}
foreach ($parent in @('BeamMC1', 'BeamMC2', 'BeamMC3', 'BeamMC4')) {
    $spriteLayers[$parent] = @()
    foreach ($tag in $sprites[$symbols[$parent]].subTags.item) {
        if ($tag.type -eq 'ShowFrameTag') { break }
        if ($tag.type -notlike 'PlaceObject*' -or $tag.placeFlagHasCharacter -ne 'true') { continue }
        $character = [int]$tag.characterId
        if (-not $sprites.ContainsKey($character)) { throw "Non-sprite laser layer in $parent" }
        $matrix = $tag.matrix
        $scaleX = if ($matrix.hasScale -eq 'true') { [double]$matrix.scaleX } else { 1.0 }
        $skew = if ($matrix.hasRotate -eq 'true') { [double]$matrix.rotateSkew0 } else { 0.0 }
        $name = "Native.$parent.depth$($tag.depth)"
        $symbols[$name] = $character
        $names += $name
        $spriteLayers[$parent] += $name
        $animationTransforms[$name] = @{
            flip_x = $false; flip_y = $false
            translate_x = [double]$matrix.translateX / 20
            translate_y = [double]$matrix.translateY / 20
            rotation = [math]::Atan2($skew, $scaleX) * 180 / [math]::PI
        }
    }
}
$rotor = $sprites[$symbols['ScannerMC5']].subTags.item |
    Where-Object { $_.type -like 'PlaceObject*' -and $_.name -eq 'scanner' } | Select-Object -First 1
if (-not $rotor) { throw 'Missing original rotating scanner child.' }
$symbols['Native.ScannerMC.rotor'] = [int]$rotor.characterId
$names += 'Native.ScannerMC.rotor'
$spotTracks = [Collections.Generic.List[object]]::new()
foreach ($parent in @('SpotMC1', 'SpotMC2', 'SpotMC3')) {
    $points = [Collections.Generic.List[object]]::new()
    $depth = $null
    $position = @(0.0, 0.0)
    foreach ($tag in $sprites[$symbols[$parent]].subTags.item) {
        if ($tag.type -like 'PlaceObject*') {
            if ($tag.name -eq 'spot') { $depth = $tag.depth }
            if ($null -ne $depth -and $tag.depth -eq $depth -and $tag.placeFlagHasMatrix -eq 'true') {
                $position = @(([double]$tag.matrix.translateX / 20), ([double]$tag.matrix.translateY / 20))
            }
        }
        if ($tag.type -eq 'ShowFrameTag') { $points.Add($position) }
    }
    if ($null -eq $depth -or $points.Count -ne [int]$sprites[$symbols[$parent]].frameCount) {
        throw "Invalid original spotlight timeline: $parent"
    }
    $spotTracks.Add($points.ToArray())
}
ConvertTo-Json -InputObject ($spotTracks.ToArray()) -Depth 4 -Compress |
    Set-Content -LiteralPath "$output\spotlights.json" -Encoding utf8NoBOM
$ids = (($names | ForEach-Object { $symbols[$_] } | Sort-Object -Unique) -join ',')
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $ids, '-format', 'sprite:png', '-export', 'sprite', "$output\sprites", $swf) 'png'
Invoke-Ffdec @('-onerror', 'abort', '-selectid', $ids, '-format', 'sprite:svg', '-export', 'sprite', "$WorkDirectory\svg", $swf) 'svg'
Invoke-Ffdec @('-onerror', 'abort', '-format', 'sound:wav', '-export', 'sound', "$output\sounds", $swf) 'sound'

$manifest = [ordered]@{ fps = [double]$xml.swf.frameRate; sprites = [ordered]@{}; audio = [ordered]@{}; tiles = @() }
$pngDirectories = @(Get-ChildItem -LiteralPath "$output\sprites" -Directory)
$svgDirectories = @(Get-ChildItem -LiteralPath "$WorkDirectory\svg" -Directory)
foreach ($name in $names) {
    $id = $symbols[$name]
    $png = $pngDirectories | Where-Object { $_.Name -eq "DefineSprite_$id" -or $_.Name -like "DefineSprite_${id}_*" } | Select-Object -First 1
    $svg = $svgDirectories | Where-Object { $_.Name -eq "DefineSprite_$id" -or $_.Name -like "DefineSprite_${id}_*" } | Select-Object -First 1
    if (-not $png -or -not $svg) { throw "Missing sprite export for $name" }
    $frames = @(Get-ChildItem -LiteralPath $png.FullName -Filter '*.png' -File | Sort-Object { [int]$_.BaseName })
    if ($frames.Count -eq 0) { throw "No frames for $name" }
    [xml]$vector = Get-Content -LiteralPath (Join-Path $svg.FullName '1.svg') -Raw
    $group = $vector.DocumentElement.ChildNodes | Where-Object LocalName -eq 'g' | Select-Object -First 1
    $offsetX = 0.0
    $offsetY = 0.0
    if ($group -and $group.transform -match '^matrix\(([^)]+)\)') {
        $matrix = $Matches[1].Split(',') | ForEach-Object { [double]::Parse($_.Trim(), [cultureinfo]::InvariantCulture) }
        $offsetX = -$matrix[4]
        $offsetY = -$matrix[5]
    }
    $labels = [ordered]@{}
    $frame = 0
    foreach ($tag in $sprites[$id].subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $labels[[string]$tag.name] = $frame }
        if ($tag.type -eq 'ShowFrameTag') { $frame++ }
    }
    $manifest.sprites[$name] = [ordered]@{
        id = $id
        x = $offsetX
        y = $offsetY
        frames = @($frames | ForEach-Object { "sprites/$($png.Name)/$($_.Name)" })
        labels = $labels
        animations = if ($animationLinks.ContainsKey($name)) { $animationLinks[$name] } else { @{} }
        layers = @($spriteLayers[$name] | Where-Object { $_ })
        flip_x = if ($animationTransforms.ContainsKey($name)) { $animationTransforms[$name].flip_x } else { $false }
        flip_y = if ($animationTransforms.ContainsKey($name)) { $animationTransforms[$name].flip_y } else { $false }
        translate_x = if ($animationTransforms.ContainsKey($name)) { $animationTransforms[$name].translate_x } else { 0 }
        translate_y = if ($animationTransforms.ContainsKey($name)) { $animationTransforms[$name].translate_y } else { 0 }
        rotation = if ($animationTransforms.ContainsKey($name) -and $animationTransforms[$name].ContainsKey('rotation')) { $animationTransforms[$name].rotation } else { 0 }
    }
}
foreach ($name in $symbols.Keys) {
    $id = $symbols[$name]
    if ($sprites.ContainsKey($id)) {
        $start = $sprites[$id].SelectSingleNode(".//item[@type='StartSoundTag']")
        if ($start) { $id = [int]$start.soundId }
    }
    if ($sounds.ContainsKey($id)) {
        $file = Get-ChildItem -LiteralPath "$output\sounds" -File | Where-Object { $_.BaseName -eq "$id" -or $_.BaseName.StartsWith("${id}_") } | Select-Object -First 1
        if ($file) { $manifest.audio[$name] = "sounds/$($file.Name)" }
    }
}
$tileSource = Get-Content -LiteralPath "$game\scripts\com\nitrome\engine_specific\TileMaker.as" -Raw
$tileArray = [regex]::Match($tileSource, 'this\.class_names = new Array\(([\s\S]*?)\);').Groups[1].Value
$manifest.tiles = @([regex]::Matches($tileArray, '"([^"]*)"') | ForEach-Object { $_.Groups[1].Value })
Copy-Item -LiteralPath "$game\fonts\114_Bit Trip7 (sRB).ttf" -Destination "$output\font.ttf"
$metadata = ($manifest | ConvertTo-Json -Depth 8).Replace("`r`n", "`n")
[IO.File]::WriteAllText("$output\art.json", $metadata + "`n", [Text.UTF8Encoding]::new($false))
"Exported $($manifest.sprites.Count) original sprites, $($manifest.tiles.Count) tile mappings, and $($manifest.audio.Count) sound linkages."
