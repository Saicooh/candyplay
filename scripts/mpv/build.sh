#!/usr/bin/env bash
# Compila mpv con el parche de LSFG en un solo ejecutable. Lo ejecuta build.ps1 dentro de MSYS2 (UCRT64).
# Uso: build.sh <mpv.tar.gz> <ffmpeg.tar.xz> <directorio de trabajo> <directorio de salida> <commit de mpv>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mpv=$(cygpath -u "$1") ffmpeg=$(cygpath -u "$2") work=$(cygpath -u "$3") out=$(cygpath -u "$4") commit=$5
prefix=mingw-w64-ucrt-x86_64
packages=(patch make diffutils)
for name in gcc nasm meson ninja pkgconf dav1d bzip2 xz zlib libplacebo libass luajit lcms2 uchardet cppwinrt \
    shaderc glslang spirv-tools spirv-cross zimg; do
    packages+=("$prefix-$name")
done
pacman -S --needed --noconfirm --noprogressbar --disable-download-timeout --overwrite='*' "${packages[@]}"

rm -rf "$work" "$out"
mkdir -p "$work"/{ffmpeg,mpv,pkgconfig} "$out/licencias"
tar -xf "$ffmpeg" -C "$work/ffmpeg" --strip-components=1
tar -xf "$mpv" -C "$work/mpv" --strip-components=1

# FFmpeg con todos sus lectores y descodificadores. Fuera queda lo que Candyplay no usa: red y codificadores,
# salvo los de las miniaturas y las capturas. ass, srt y webvtt sirven para buscar en los subtítulos.
cd "$work/ffmpeg"
./configure --prefix="$work/listo" --target-os=mingw32 --arch=x86_64 --pkg-config=pkgconf --pkg-config-flags=--static \
    --disable-autodetect --disable-debug --disable-doc --disable-programs --disable-network \
    --enable-d3d11va --enable-dxva2 --enable-libdav1d --enable-zlib --enable-bzlib --enable-lzma --enable-iconv \
    --disable-encoders --enable-encoder=mjpeg,png,rawvideo \
    --disable-muxers --enable-muxer=ass,image2,rawvideo,srt,webvtt \
    --disable-protocols --enable-protocol=file \
    --disable-indevs --disable-outdevs --enable-indev=lavfi \
    --disable-filters --enable-filter=aformat,anull,anullsrc,aresample,atempo,bwdif,colorspace,crop,format,fps \
    --enable-filter=hflip,null,pad,pan,rotate,scale,setsar,testsrc2,transpose,vflip,volume,yadif
make -j"$(nproc)" > /dev/null
make install > /dev/null

# MSYS2 no describe cómo enlazar estas bibliotecas dentro del ejecutable
ucrt=$(cygpath -m /ucrt64)
describe() {
    printf 'Name: %s\nDescription: %s\nVersion: %s\nCflags: -I%s\nLibs: -L%s %s\n' \
        "$1" "$1" "$(pkgconf --modversion "$1")" "$ucrt/include/$2" "$ucrt/lib" "${*:3}" > "$work/pkgconfig/$1.pc"
}
describe shaderc '' -lshaderc_combined -lglslang -lMachineIndependent -lGenericCodeGen -lOSDependent \
    -lglslang-default-resource-limits -lSPIRV -lSPIRV-Tools-opt -lSPIRV-Tools -lstdc++
describe spirv-cross-c-shared spirv_cross -lspirv-cross-c -lspirv-cross-reflect -lspirv-cross-cpp -lspirv-cross-msl \
    -lspirv-cross-hlsl -lspirv-cross-glsl -lspirv-cross-core -lspirv-cross-util -lstdc++
# Solo lo pide la descripción de libplacebo. mpv dibuja con Direct3D 11.
describe vulkan '' ''
export PKG_CONFIG_PATH="$work/pkgconfig:$work/listo/lib/pkgconfig"

cd "$work/mpv"
# lsfg.patch es mpv-lsfg-source.patch de HyperMPV v2.6, sin cambios y con las licencias de mpv:
# https://github.com/Kristijan1001/HyperMPV. Lo que corrige Candyplay va aparte.
for name in lsfg candyplay; do
    patch -p1 --quiet --no-backup-if-mismatch < "$here/$name.patch"
done
# Candyplay vuelve a preparar los modelos de escalado si cambia la versión, así que incluye lo que los compila
version=$( (cat "$here"/*.patch; pacman -Q "$prefix"-{libplacebo,shaderc,glslang,spirv-tools,spirv-cross}) | sha256sum | cut -c1-8)
echo "0.42.0-candyplay-$version" > MPV_VERSION
map=$work/mapa.txt
link="-static -Wl,-Map=$(cygpath -m "$map")"
# Sin lo que Candyplay no usa: discos, JavaScript y otras salidas de vídeo
meson setup build --buildtype=release --wrap-mode=nodownload \
    --default-library=static -Dprefer_static=true -Dc_link_args="$link" -Dcpp_link_args="$link" \
    -Dlibmpv=false -Dbuild-date=false -Dlua=luajit -Dd3d11=enabled -Dwin32-smtc=enabled \
    -Dmanpage-build=disabled -Djavascript=disabled -Dcdda=disabled -Ddvda=disabled -Ddvdnav=disabled \
    -Dlibbluray=disabled -Dlibarchive=disabled -Dlibcurl=disabled -Drubberband=disabled \
    -Dvapoursynth=disabled -Dcaca=disabled -Dsixel=disabled -Dvaapi=disabled -Djpeg=disabled -Dvulkan=disabled
ninja -C build mpv.exe
strip -o "$out/mpv.exe" build/mpv.exe

# Todo va dentro del ejecutable. Si falta algo en otro equipo, es mejor saberlo ahora.
system=$(cygpath -u "$SYSTEMROOT")/System32
for dll in $(objdump -p "$out/mpv.exe" | awk '/DLL Name:/ {print $3}'); do
    if [[ $dll != api-ms-* && ! -f $system/$dll ]]; then
        echo "mpv.exe necesita $dll, que no forma parte de Windows." >&2
        exit 1
    fi
done

# De dónde sale cada pieza y con qué licencia
cp LICENSE.GPL LICENSE.LGPL Copyright "$here"/{lsfg.patch,candyplay.patch,build.sh,build.ps1} "$out/licencias/"
mkdir "$out/licencias/ffmpeg"
cp "$work"/ffmpeg/{LICENSE.md,COPYING.LGPLv2.1} "$out/licencias/ffmpeg/"
{
    cat << EOT
mpv se compila con build.ps1 y build.sh a partir de este código:
https://github.com/mpv-player/mpv/archive/$commit.tar.gz

Después se aplican lsfg.patch (HyperMPV v2.6, https://github.com/Kristijan1001/HyperMPV) y candyplay.patch.
Incluye $(basename "$ffmpeg" .tar.xz) sin modificar: https://ffmpeg.org/releases/$(basename "$ffmpeg")
El conjunto se distribuye con la GPL versión 3.

Las demás bibliotecas son paquetes de MSYS2 sin modificar. Su código está en https://repo.msys2.org/mingw/sources/
Paquete, versión, página del proyecto y licencia:

EOT
    # El enlazador anota de qué bibliotecas ha tomado algo
    grep -o '/ucrt64/lib/[^ ()]*\.a' "$map" | sort -u | xargs -n1 realpath | sort -u | xargs pacman -Qqo | sort -u |
        while read -r package; do
            LC_ALL=C pacman -Qi "$package" |
                awk -F' : ' '/^(Name|Version|URL|Licenses)/ {printf "%s%s", sep, $2; sep = " | "} END {print ""}'
            name=${package#"$prefix"-}
            mkdir "$out/licencias/$name"
            # Algunos paquetes no traen el texto de su licencia, así que está aquí
            if [[ -d $here/licencias/$name ]]; then
                cp "$here/licencias/$name"/* "$out/licencias/$name/"
            else
                pacman -Qlq "$package" | { grep '/share/licenses/[^/]*/$' || true; } | xargs -rI{} cp -r {}. "$out/licencias/$name"
            fi
            if [[ -z $(ls "$out/licencias/$name") ]]; then
                echo "Falta la licencia de $name en scripts/mpv/licencias." >&2
                exit 1
            fi
        done
} > "$out/licencias/LEEME.txt"
