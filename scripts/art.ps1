# Get the example images, already converted when scripts/art-pin.json matches the current recipe.
param([switch]$Force)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
. "$PSScriptRoot/assets.ps1"
New-Item -ItemType Directory -Force -Path .tools | Out-Null

# Ignore line endings because Git changes them on Windows.
$text = ('art.json', 'art.mjs' | ForEach-Object { [IO.File]::ReadAllText("$PSScriptRoot/$_") -replace "`r" }) -join ''
$sha = [Security.Cryptography.SHA256]::Create()
$recipe = [BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($text))) -replace '-'
$stamp = '.tools/art-pin.txt'
if (!$Force -and (Test-Path "$PSScriptRoot/art-pin.json")) {
    $pin = Get-Content -Raw "$PSScriptRoot/art-pin.json" | ConvertFrom-Json
    if ($pin.recipe -eq $recipe) {
        if ((Test-Path public/art) -and (Test-Path $stamp) -and ((Get-Content $stamp -Raw).Trim() -eq $pin.hash)) { return }
        Expand-PinnedAsset $pin '.tools/art.zip' 'public/art'
        Set-Content -LiteralPath $stamp -Value $pin.hash -Encoding ascii
        return
    }
}
if (Test-Path $stamp) { Remove-Item -LiteralPath $stamp }
New-Item -ItemType Directory -Force -Path .tools/art | Out-Null
$art = Get-Content -Raw scripts/art.json | ConvertFrom-Json
foreach ($item in $art.PSObject.Properties) {
    Get-VerifiedAsset $item.Value.url ".tools/art/$($item.Name)" $item.Value.hash
}
& node.exe scripts/art.mjs .tools/art public/art
if ($LASTEXITCODE -ne 0) { throw 'No se pudieron convertir las imagenes de ejemplo.' }
Set-Content -LiteralPath .tools/art-recipe.txt -Value $recipe -Encoding ascii
