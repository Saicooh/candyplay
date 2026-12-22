param([switch]$AssetsOnly,[switch]$Dev)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:Path = "$HOME\.cargo\bin;$env:Path"
$mingw = $env:CANDYPLAY_MINGW_BIN
if (!$mingw -and (Test-Path .tools/mingw-bin.txt)) { $mingw = (Get-Content .tools/mingw-bin.txt -Raw).Trim() }
if ($mingw) { $env:Path = "$mingw;$env:Path" }

function Get-VerifiedAsset($Url,$Path,$Sha256) {
    if ((Test-Path -LiteralPath $Path) -and ((Get-FileHash -LiteralPath $Path).Hash -eq $Sha256)) {return}
    $temp = "$Path.part"
    & curl.exe --fail --silent --show-error --location --retry 2 --output $temp $Url
    if ($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $temp).Hash -ne $Sha256) {
        throw "No se pudo verificar $Url"
    }
    Move-Item -LiteralPath $temp -Destination $Path -Force
}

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
Write-Output "Listo: $((Resolve-Path "$out/Candyplay.exe").Path)"
