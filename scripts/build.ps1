param([switch]$AssetsOnly,[switch]$Dev)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:Path = "$HOME\.cargo\bin;$env:Path"
$mingw = $env:CANDYPLAY_MINGW_BIN
if (!$mingw -and (Test-Path .tools/mingw-bin.txt)) { $mingw = (Get-Content .tools/mingw-bin.txt -Raw).Trim() }
if ($mingw) { $env:Path = "$mingw;$env:Path" }

. "$PSScriptRoot/assets.ps1"

New-Item -ItemType Directory -Force -Path public/art,.tools/mpv | Out-Null
$art = Get-Content -Raw scripts/art.json | ConvertFrom-Json
foreach ($item in $art.PSObject.Properties) {
    Get-VerifiedAsset $item.Value.url "public/art/$($item.Name)" $item.Value.hash
}
if (!(Test-Path .tools/mpv/mpv.exe) -or !(Test-Path .tools/mpv/d3dcompiler_43.dll)) {
    Get-VerifiedAsset 'https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-x86_64-20261210-git-afd386480c.7z' '.tools/mpv.7z' 'F91B579ECBBF620C7DCD4DE100E5A79589FB5EA224E9D2E95C78C792D5EEA63A'
    & tar.exe -xf .tools/mpv.7z -C .tools/mpv mpv.exe d3dcompiler_43.dll
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo extraer mpv.' }
}
# Es opcional. Sin este segundo mpv, el modo Fluido usa la interpolacion del primero.
try { & "$PSScriptRoot/lossless/build.ps1" } catch { Write-Warning "No se pudo preparar el reproductor para Lossless Scaling. $_" }
if ($AssetsOnly) {return}
if ($Dev) {
    & .\node_modules\.bin\tauri.cmd dev
    exit $LASTEXITCODE
}
& npm.cmd run build
if ($LASTEXITCODE -ne 0) { throw 'Error al compilar la interfaz.' }
& cargo.exe build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol --locked
if ($LASTEXITCODE -ne 0) { throw 'Error al compilar Candyplay.' }
$out = 'build/Candyplay'
New-Item -ItemType Directory -Force -Path "$out/mpv" | Out-Null
Copy-Item -LiteralPath src-tauri/target/release/candyplay.exe -Destination "$out/Candyplay.exe" -Force
if (Test-Path src-tauri/target/release/WebView2Loader.dll) {
    Copy-Item -LiteralPath src-tauri/target/release/WebView2Loader.dll -Destination $out -Force
}
Copy-Item -LiteralPath .tools/mpv/mpv.exe,.tools/mpv/d3dcompiler_43.dll -Destination "$out/mpv" -Force
# Los escaladores van dentro del ejecutable y sus licencias piden un aviso que se pueda leer
$notices = Get-ChildItem src-tauri/src/player/shaders/*.glsl | Group-Object {
    ((Get-Content -LiteralPath $_.FullName -Encoding UTF8 -Raw) -split '(?m)^(?=//!|[^/\r\n])')[0]
} | ForEach-Object { ($_.Group.Name -join ', ') + "`r`n`r`n" + ($_.Name -replace '(?m)^// ?', '').Trim() }
[IO.File]::WriteAllText("$PWD/$out/licencias-escaladores.txt", ($notices -join "`r`n`r`n$('-' * 72)`r`n`r`n"))
if (Test-Path "$out/mpv-lossless") { Remove-Item -LiteralPath "$out/mpv-lossless" -Recurse -Force }
if (Test-Path .tools/mpv-lossless/receta.txt) {
    Copy-Item -LiteralPath .tools/mpv-lossless -Destination $out -Recurse
} else {
    Write-Warning 'Esta copia no podra usar Lossless Scaling porque falta .tools/mpv-lossless.'
}
Write-Output "Listo: $((Resolve-Path "$out/Candyplay.exe").Path)"
