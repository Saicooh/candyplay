<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Descargar para Windows</b></a> · <a href="README.md">English</a></p>

![Una línea que se mueve compara un vídeo de 480p tal cual con el mismo vídeo en Candyplay, más nítido y fluido](.github/assets/comparison.webp)

<p align="center"><sub>A la izquierda, un vídeo de 480p a 25 fps. A la derecha, el mismo vídeo en Candyplay con el escalado Nítido y el modo Fluido.<br>Escena de <a href="https://morevnaproject.org/anime/episode-3">Morevna, episodio 3</a>, de Morevna Project, <a href="https://creativecommons.org/licenses/by-sa/4.0/deed.es">CC BY-SA 4.0</a>.</sub></p>

- Agrupa tus vídeos por serie y temporada sin moverlos ni renombrarlos.
- Retoma cada episodio donde lo dejaste, incluso si cambias de versión.
- Detecta las introducciones y los créditos que se repiten entre episodios y te ofrece saltarlos.
- Busca una frase en los subtítulos sin que te salgan diálogos de escenas futuras.
- Amplía los vídeos antiguos con ArtCNN, Anime4K, FSR, NIS o SGSR.
- Suaviza el movimiento con [Lossless Scaling](https://store.steampowered.com/app/993090/) si lo tienes instalado.

![Biblioteca de ejemplo de Candyplay con el episodio actual y las series en curso](.github/assets/candyplay.png)

## Instalación

1. Descarga el archivo que termina en `-setup.exe` de la [última versión](https://github.com/Saicooh/candyplay/releases/latest) y ábrelo. Necesitas Windows 10 u 11 de 64 bits.
2. Windows puede avisarte de que no reconoce la aplicación, porque el instalador no está firmado con un certificado de pago. Elige **Más información → Ejecutar de todas formas**.
3. Abre Candyplay y arrastra un vídeo a la ventana, o elige **Añadir carpeta** para importar una serie completa.

La descarga ocupa unos 21 MB y, ya instalado, 65 MB. El reproductor va incluido, así que no necesitas mpv ni códecs.

Cuando haya una versión nueva aparecerá el botón **Actualizar** en la barra lateral. Candyplay lo comprueba en GitHub al abrirse y puedes desactivarlo en **Ajustes → Biblioteca**.

## Modo Fluido

El modo Fluido crea imágenes intermedias entre los fotogramas del vídeo. Se activa en **Ajustes → Reproducción → Modo de imagen** o con la tecla `I` durante el vídeo.

Si tienes Lossless Scaling en Steam, Candyplay lo encuentra solo y genera con él una imagen para cada refresco de la pantalla. No hace falta abrirlo ni configurarlo. Sin él, con vídeos HDR o si la tarjeta gráfica no llega, se usa la interpolación de mpv.

Candyplay lee los archivos de Lossless Scaling donde están instalados y no los copia. En **Ajustes → Reproducción → Escalado y fluidez** puedes elegir entre LSFG 4, LSFG 3.1 y LSFG 3.1 ligero, o dejar de usarlo. Para compararlos con la misma escena, pulsa `R` durante el vídeo.

Con **Mostrar FPS**, en esa misma sección, verás en una esquina los fotogramas por segundo del vídeo y los que se muestran, por ejemplo 24 / 240.

## Escalado

Cuando el vídeo es más pequeño que la pantalla, puedes elegir cómo se amplía:

- Definido y Nítido usan [ArtCNN](https://github.com/Artoriuz/ArtCNN), que reconstruye las líneas de los dibujos.
- FSR, NIS y SGSR son los escaladores de AMD, NVIDIA y Qualcomm. No hace falta una tarjeta gráfica de su marca.
- [Anime4K](https://github.com/bloc97/Anime4K) repara las líneas, también en vídeos que no se amplían.

Se cambia en **Ajustes → Reproducción → Escalado y fluidez** o, durante el vídeo, en **Más opciones → Escalado**. Ahí están también las opciones de cada uno, como la nitidez de FSR o el modo de Anime4K.

La primera vez que uses un escalador, Candyplay tardará unos segundos en prepararlo. Si la tarjeta gráfica no llega a tiempo, vuelve al escalado normal.

## Privacidad

Tus vídeos y tu historial se quedan en tu equipo. Lo que sí envía Candyplay son los títulos de las series, para buscar portadas y sinopsis en AniList y, si lo configuras, en TMDB. Al buscar actualizaciones solo consulta en GitHub cuál es la última versión.

En **Ajustes → Biblioteca** puedes desactivar la búsqueda automática o añadir tu [token de lectura de TMDB](https://developer.themoviedb.org/docs/authentication-application).

## Idiomas

Candyplay está en español y en inglés. Usa el idioma de Windows, salvo que elijas otro en **Ajustes → Apariencia**.

Para añadir uno más, copia [`locales/en.json`](locales/en.json) con el código del idioma, por ejemplo `locales/fr.json`, y traduce los textos. Aparecerá en Ajustes sin cambiar nada más. `npm.cmd test` te avisa si falta algún texto.

## Compilar Candyplay

Necesitas Node.js con npm y [las herramientas de Tauri para Windows](https://v2.tauri.app/start/prerequisites/). Abre PowerShell en la carpeta del proyecto y ejecuta:

```powershell
npm.cmd ci
npm.cmd run release
```

La aplicación queda en `build\Candyplay`, junto a su instalador.

La primera vez se compila la versión de [mpv](https://mpv.io/) de Candyplay con [esta receta](scripts/mpv/build.sh). Tarda unos minutos, ocupa unos 3 GB en `.tools` y no funciona si la ruta del proyecto tiene espacios o acentos. Si falla, se descarga un mpv ya compilado, que no puede usar Lossless Scaling.

<details>
<summary>Desarrollo y pruebas</summary>

Para abrir la aplicación en modo de desarrollo, usa `npm.cmd run desktop`. Las comprobaciones y las pruebas se ejecutan así:

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

Para publicar una versión, cambia el número en `package.json` y sube una etiqueta con ese mismo número, como `v0.2.0`. GitHub compila el instalador y crea la publicación.

</details>

## Más adelante

- Sincronizar tu progreso con MyAnimeList y AniList.

## Licencia

Candyplay es software libre con licencia [GPL-3.0](LICENSE). Las licencias de mpv, FFmpeg y los demás componentes se instalan con la aplicación, en `mpv\licencias` y `licencias.txt`.

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
