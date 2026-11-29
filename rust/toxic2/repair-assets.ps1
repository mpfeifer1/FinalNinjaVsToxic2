param([Parameter(Mandatory=$true)][string]$Tools)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
Set-Location $root
$out = 'rust\assets\toxic2'
[xml]$xml = Get-Content "$out\original\timeline.xml" -Raw
$metadata = Get-Content "$out\art.json" -Raw | ConvertFrom-Json -AsHashtable
foreach ($animation in $metadata.animations.Values) {
    $sprite = $xml.SelectSingleNode("//item[@spriteId='$($animation.id)']")
    $display = @{}
    $label = 'default'
    $states = @{}
    $registration = @{}
    foreach ($tag in $sprite.subTags.item) {
        if ($tag.type -eq 'FrameLabelTag') { $label = [string]$tag.name }
        if ($tag.type -eq 'RemoveObject2Tag') { $display.Remove([int]$tag.depth) }
        if ($tag.type -eq 'PlaceObject2Tag') {
            $depth = [int]$tag.depth
            if (!$display.ContainsKey($depth) -or $tag.placeFlagMove -ne 'true') {
                $display[$depth] = @{name=''; id=0; matrix=@(0.0,0.0,1.0,1.0)}
            }
            $entry = $display[$depth]
            if ($tag.placeFlagHasName -eq 'true') { $entry.name = [string]$tag.name }
            if ($tag.placeFlagHasCharacter -eq 'true') { $entry.id = [int]$tag.characterId }
            if ($tag.placeFlagHasMatrix -eq 'true') {
                $m = $tag.matrix
                $sx=1.0; $sy=1.0
                if ($m.hasScale -eq 'true') { $sx=[double]$m.scaleX; $sy=[double]$m.scaleY }
                $entry.matrix = @(([double]$m.translateX/20),([double]$m.translateY/20),$sx,$sy)
            }
        }
        if ($tag.type -eq 'ShowFrameTag' -and !$registration.ContainsKey($label)) {
            $entry = $display.Values | Where-Object name -eq 'anim' | Select-Object -First 1
            if ($entry) {
                $states[$label] = $entry.id
                $registration[$label] = $entry.matrix
            }
        }
    }
    $animation.states = $states
    $animation.registration = $registration
}
$java = Join-Path $Tools 'java\jdk-21.0.13.1+2-jre\bin\java.exe'
$ffdec = Join-Path $Tools 'ffdec\ffdec.jar'
if (!(Test-Path "$out\original\registration\427.png")) {
    & $java -jar $ffdec -selectid 427 -format sprite:svg -export sprite "$out\registration-export" 'games\toxic2.swf' | Out-Null
    New-Item "$out\original\registration" -ItemType Directory -Force | Out-Null
    Copy-Item "$out\registration-export\DefineSprite_427\1.svg" "$out\original\registration\427.svg" -Force
    & $java -jar $ffdec -selectid 427 -format sprite:png -export sprite "$out\registration-raster" 'games\toxic2.swf' | Out-Null
    Copy-Item "$out\registration-raster\DefineSprite_427\1.png" "$out\original\registration\427.png"
    Remove-Item "$out\registration-export" -Recurse -Force
    Remove-Item "$out\registration-raster" -Recurse -Force
}
if (!(Test-Path "$out\background-export")) {
    & $java -jar $ffdec -selectid 2307,2310 -format sprite:png -export sprite "$out\background-export" 'games\toxic2.swf' | Out-Null
}
if (!(Test-Path "$out\background-source")) {
    & $java -jar $ffdec -selectid 2307,2310 -format sprite:svg -export sprite "$out\background-source" 'games\toxic2.swf' | Out-Null
}
New-Item "$out\backgrounds" -ItemType Directory -Force | Out-Null
$backgrounds = @{}
foreach ($layer in @(@('pipes',2307),@('big_pipes',2310))) {
    $name=$layer[0]; $id=$layer[1]
    Copy-Item "$out\background-export\DefineSprite_$id\1.png" "$out\backgrounds\$name.png" -Force
    Copy-Item "$out\background-source\DefineSprite_$id\1.svg" "$out\backgrounds\$name.svg" -Force
    $svg=Get-Content "$out\backgrounds\$name.svg" -Raw
    $m=[regex]::Match($svg,'<g transform="matrix\([^,]+,[^,]+,[^,]+,[^,]+, ([^,]+), ([^)]+)\)')
    if (!$m.Success) { throw "No registration transform for $name" }
    $backgrounds[$name]=@{id=$id; file="backgrounds/$name.png"; origin=@(-[double]$m.Groups[1].Value,-[double]$m.Groups[2].Value)}
}
$metadata.backgrounds=$backgrounds
$metadata | ConvertTo-Json -Depth 20 -Compress | Set-Content "$out\art.json"
Remove-Item "$out\background-export","$out\background-source" -Recurse -Force
Write-Output 'Recovered original animation registration matrices and both gameplay parallax layers.'
