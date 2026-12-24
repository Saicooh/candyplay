#!/usr/bin/env bash
# Compila mpv con el parche de LSFG. Lo ejecuta build.ps1 dentro de MSYS2 (UCRT64).
# Uso: build.sh <mpv.tar.gz> <directorio de trabajo> <directorio de salida> <commit de mpv>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source=$(cygpath -u "$1") work=$(cygpath -u "$2") out=$(cygpath -u "$3") commit=$4
prefix=mingw-w64-ucrt-x86_64
packages=(patch)
for name in gcc meson ninja pkgconf ffmpeg libplacebo libass luajit lcms2 uchardet cppwinrt \
    shaderc spirv-cross libjpeg-turbo zimg vulkan-headers ffnvcodec-headers; do
    packages+=("$prefix-$name")
done
pacman -S --needed --noconfirm --noprogressbar --disable-download-timeout --overwrite='*' "${packages[@]}"

rm -rf "$work" "$out"
mkdir -p "$work" "$out/licencias"
tar -xzf "$source" -C "$work" --strip-components=1
cd "$work"
# lsfg.patch es mpv-lsfg-source.patch de HyperMPV v2.6, sin cambios y con las licencias de mpv:
# https://github.com/Kristijan1001/HyperMPV. Lo que corrige Candyplay va aparte.
for name in lsfg candyplay; do
    patch -p1 --quiet --no-backup-if-mismatch < "$here/$name.patch"
done
# Candyplay vuelve a preparar los modelos de escalado si cambia la versión, así que incluye lo que los compila
version=$( (cat "$here"/*.patch; pacman -Q "$prefix"-{libplacebo,shaderc,spirv-cross}) | sha256sum | cut -c1-8)
echo "0.42.0-candyplay-$version" > MPV_VERSION
# Sin lo que Candyplay no usa: discos, JavaScript y otras salidas de vídeo
meson setup build --buildtype=release --wrap-mode=nodownload \
    -Dlibmpv=false -Dbuild-date=false -Dlua=luajit -Dd3d11=enabled -Dwin32-smtc=enabled \
    -Dmanpage-build=disabled -Djavascript=disabled -Dcdda=disabled -Ddvda=disabled -Ddvdnav=disabled \
    -Dlibbluray=disabled -Dlibarchive=disabled -Dlibcurl=disabled -Drubberband=disabled \
    -Dvapoursynth=disabled -Dcaca=disabled -Dsixel=disabled -Dvaapi=disabled
ninja -C build mpv.exe
strip -o "$out/mpv.exe" build/mpv.exe

# Las bibliotecas de MSYS2 que necesita el ejecutable y las que necesitan ellas
system=$(cygpath -u "$SYSTEMROOT")/System32
collect() {
    local dll
    for dll in $(objdump -p "$1" | awk '/DLL Name:/ {print $3}'); do
        if [[ -f $out/$dll || $dll == api-ms-* ]]; then continue; fi
        if [[ -f /ucrt64/bin/$dll ]]; then
            cp "/ucrt64/bin/$dll" "$out/"
            collect "$out/$dll"
        elif [[ ! -f $system/$dll ]]; then
            echo "Falta $dll, que necesita $(basename "$1")." >&2
            exit 1
        fi
    done
}
collect "$out/mpv.exe"

# De dónde sale cada pieza y con qué licencia
cp LICENSE.GPL LICENSE.LGPL Copyright "$here"/{lsfg.patch,candyplay.patch,build.sh,build.ps1} "$out/licencias/"
{
    cat << EOF
mpv se compila con build.ps1 y build.sh a partir de este código:
https://github.com/mpv-player/mpv/archive/$commit.tar.gz

Después se aplican lsfg.patch (HyperMPV v2.6, https://github.com/Kristijan1001/HyperMPV) y candyplay.patch.
El conjunto se distribuye con la GPL versión 3 o posterior, que es la que pide FFmpeg.

Las bibliotecas son paquetes de MSYS2 sin modificar. Su código está en https://repo.msys2.org/mingw/sources/
Paquete, versión, página del proyecto y licencia:

EOF
    (cd "$out" && ls ./*.dll) | sed 's|^\./|/ucrt64/bin/|' | xargs pacman -Qqo | sort -u | while read -r package; do
        LC_ALL=C pacman -Qi "$package" |
            awk -F' : ' '/^(Name|Version|URL|Licenses)/ {printf "%s%s", sep, $2; sep = " | "} END {print ""}'
        # Algunos paquetes no traen el texto de su licencia
        while read -r file; do
            mkdir -p "$out/licencias/${package#"$prefix"-}"
            cp "$file" "$out/licencias/${package#"$prefix"-}/"
        done < <(pacman -Qlq "$package" | grep '/share/licenses/.*[^/]$')
    done
} > "$out/licencias/LEEME.txt"
