# Deja en .tools/mpv el reproductor de Candyplay: un mpv que también genera fotogramas con la Lossless.dll del usuario.
# Se compila con un MSYS2 propio, dentro de .tools, y solo si ha cambiado la receta.
param([switch]$Force)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../assets.ps1"
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$tools = Join-Path $root '.tools'
$out = Join-Path $tools 'mpv'
$commit = 'ec87451370bfe19ad36976bc27658cce1648828d'

$files = Get-ChildItem $PSScriptRoot -Recurse -File | Sort-Object FullName
$recipe = ($files | ForEach-Object { (Get-FileHash $_.FullName).Hash.Substring(0, 16) }) -join ' '
$stamp = Join-Path $out 'receta.txt'
if (!$Force -and (Test-Path $stamp) -and ((Get-Content $stamp -Raw).Trim() -eq $recipe)) { return }

if ($tools -match '[^\x21-\x7E]') {
    throw "MSYS2 no funciona en rutas con espacios o acentos: $tools"
}
Write-Output 'Preparando el reproductor. La primera vez tarda varios minutos.'
New-Item -ItemType Directory -Force -Path $tools | Out-Null
$msys = Join-Path $tools 'msys64'
$bash = Join-Path $msys 'usr/bin/bash.exe'
$ready = Join-Path $msys 'candyplay-listo'
# Con --overwrite se puede repetir una instalacion que se corto a mitad de un paquete
$update = 'pacman -Syuu --noconfirm --noprogressbar --disable-download-timeout --overwrite=*'
# Los servicios de claves de MSYS2 siguen abiertos al terminar y bloquean su carpeta
function Close-Msys { Get-Process | Where-Object { $_.Path -like "$msys\*" } | Stop-Process -Force }

$saved = $env:MSYSTEM, $env:CHERE_INVOKING, $env:MSYS2_PATH_TYPE, $env:HOME, $env:Path
try {
    $env:MSYSTEM = 'UCRT64'
    $env:CHERE_INVOKING = '1'
    # Sin heredar el PATH, para no mezclar otros compiladores
    $env:MSYS2_PATH_TYPE = 'minimal'
    # Con HOME, MSYS2 no termina de instalarse y lee los archivos personales del usuario
    $env:HOME = $null
    Close-Msys
    if (!(Test-Path $ready)) {
        # Una instalacion que se corto a medias no se puede aprovechar
        if (Test-Path $msys) { Remove-Item -LiteralPath $msys -Recurse -Force }
        $installer = Join-Path $tools 'msys2-base.exe'
        Get-VerifiedAsset 'https://github.com/msys2/msys2-installer/releases/download/2026-12-16/msys2-base-x86_64-20261216.sfx.exe' $installer 'A05733F07E50A41649316ED7D850F50ECAF1750B2A1BFBA3FD31F9D9DFE41024'
        & $installer -y "-o$tools" | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'No se pudo extraer MSYS2.' }
        # La primera sesion crea las claves con las que se comprueban los paquetes
        & $bash -lc 'pacman-key --init && pacman-key --populate msys2' | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'No se pudo instalar MSYS2.' }
        New-Item -ItemType File -Path $ready | Out-Null
        Remove-Item -LiteralPath $installer
    }
    $lock = Join-Path $msys 'var/lib/pacman/db.lck'
    if (Test-Path $lock) { Remove-Item -LiteralPath $lock }
    # Si se actualiza el propio MSYS2, la primera vez se cierra sin terminar
    & $bash -lc $update
    & $bash -lc $update
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo actualizar MSYS2.' }

    $source = Join-Path $tools 'mpv-source.tar.gz'
    Get-VerifiedAsset "https://github.com/mpv-player/mpv/archive/$commit.tar.gz" $source 'E6E70EA8FCEC70F6F0FA71230E2936B97064D96902950AB1237F013F7E99AD99'
    $ffmpeg = Join-Path $tools 'ffmpeg-9.1.tar.xz'
    Get-VerifiedAsset 'https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz' $ffmpeg '1A4D394AE63D190A526CD052EB4415C156B5C5E2DF37EFAB41A7DE0B8FDE2433'
    # Se compila aparte para no perder el que ya funciona si algo falla
    $new = "$out-nuevo"
    $paths = "$PSScriptRoot/build.sh", $source, $ffmpeg, "$out-src", $new | ForEach-Object { $_ -replace '\\', '/' }
    & $bash -l @paths $commit
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar mpv.' }
    # Sin las bibliotecas de MSYS2 a mano, como en cualquier otro equipo
    $env:Path = "$env:SystemRoot\System32"
    & "$new/mpv.exe" --version | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'El mpv compilado no funciona.' }
    Set-Content -LiteralPath "$new/receta.txt" -Value $recipe -Encoding ascii
    if (Test-Path $out) { Remove-Item -LiteralPath $out -Recurse -Force }
    Move-Item -LiteralPath $new -Destination $out
} finally {
    Close-Msys
    $env:MSYSTEM, $env:CHERE_INVOKING, $env:MSYS2_PATH_TYPE, $env:HOME, $env:Path = $saved
}
