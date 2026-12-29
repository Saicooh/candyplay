param([switch]$AssetsOnly,[switch]$Dev)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:Path = "$HOME\.cargo\bin;$env:Path"
$mingw = $env:CANDYPLAY_MINGW_BIN
if (!$mingw -and (Test-Path .tools/mingw-bin.txt)) { $mingw = (Get-Content .tools/mingw-bin.txt -Raw).Trim() }
if ($mingw) { $env:Path = "$mingw;$env:Path" }

. "$PSScriptRoot/assets.ps1"

& "$PSScriptRoot/art.ps1"
& node.exe scripts/licenses.mjs .tools/licencias.txt
if ($LASTEXITCODE -ne 0) { throw 'No se pudieron reunir las licencias.' }
try {
    # Use the mpv published by the mpv workflow while it matches the recipe in scripts/mpv.
    if (Test-Path "$PSScriptRoot/mpv.json") {
        $pin = Get-Content -Raw "$PSScriptRoot/mpv.json" | ConvertFrom-Json
        # Same calculation as mpv/build.ps1. Editing that file would change the recipe.
        $files = Get-ChildItem "$PSScriptRoot/mpv" -Recurse -File | Sort-Object FullName
        $recipe = ($files | ForEach-Object { (Get-FileHash $_.FullName).Hash.Substring(0, 16) }) -join ' '
        $stamp = '.tools/mpv/receta.txt'
        $current = (Test-Path $stamp) -and ((Get-Content $stamp -Raw).Trim() -eq $recipe)
        if (!$current -and $pin.recipe -eq $recipe) {
            Expand-PinnedAsset $pin '.tools/mpv.zip' '.tools/mpv'
        }
    }
    & "$PSScriptRoot/mpv/build.ps1"
} catch {
    # CI requires the custom mpv build for frame generation.
    if ($env:CI) { throw }
    Write-Warning "No se pudo compilar el mpv de Candyplay. $_"
    if (!(Test-Path .tools/mpv/mpv.exe)) {
        Write-Warning 'Se usara uno ya compilado, sin Lossless Scaling y el triple de grande.'
        Get-VerifiedAsset 'https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-x86_64-20261210-git-afd386480c.7z' '.tools/mpv.7z' 'F91B579ECBBF620C7DCD4DE100E5A79589FB5EA224E9D2E95C78C792D5EEA63A'
        New-Item -ItemType Directory -Force -Path .tools/mpv | Out-Null
        & tar.exe -xf .tools/mpv.7z -C .tools/mpv mpv.exe d3dcompiler_43.dll
        if ($LASTEXITCODE -ne 0) { throw 'No se pudo extraer mpv.' }
    }
}
if ($AssetsOnly) { return }
if ($Dev) {
    & .\node_modules\.bin\tauri.cmd dev
    exit $LASTEXITCODE
}
& .\node_modules\.bin\tauri.cmd build
if ($LASTEXITCODE -ne 0) { throw 'Error al compilar Candyplay.' }
$release = 'src-tauri/target/release'
$out = 'build/Candyplay'
if (Test-Path $out) { Remove-Item -LiteralPath $out -Recurse -Force }
New-Item -ItemType Directory -Force -Path $out | Out-Null
Copy-Item -LiteralPath "$release/candyplay.exe" -Destination "$out/Candyplay.exe"
if (Test-Path "$release/WebView2Loader.dll") { Copy-Item -LiteralPath "$release/WebView2Loader.dll" -Destination $out }
Copy-Item -LiteralPath .tools/mpv -Destination $out -Recurse
Copy-Item -LiteralPath LICENSE,.tools/licencias.txt -Destination $out
$installer = Get-ChildItem "$release/bundle/nsis/*-setup.exe" | Sort-Object LastWriteTime | Select-Object -Last 1
Copy-Item -LiteralPath $installer.FullName -Destination build
Write-Output "Listo: $((Resolve-Path "$out/Candyplay.exe").Path)"
Write-Output "Instalador: $((Resolve-Path "build/$($installer.Name)").Path)"
