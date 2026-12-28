<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Descargar para Windows</b></a> · <a href="README.md">English</a></p>

![La cámara se acerca a Saiki mientras gira la cabeza. El pelo y la montura de las gafas se ven más definidos con Anime4K, a la derecha.](.github/assets/comparison.webp)

<p align="center"><sub>Fíjate en la montura de las gafas de Saiki. A la izquierda, escalado Normal. A la derecha, Anime4K (A + A, UL).<br>Ambos lados muestran el mismo recorte del episodio 1, escalado de 720p a 4K.</sub></p>

- Agrupa tus vídeos por serie y temporada sin moverlos ni renombrarlos.
- Retoma cada episodio donde lo dejaste, incluso si cambias de versión.
- Detecta las introducciones y los créditos que se repiten entre episodios y te ofrece saltarlos.
- Busca una frase en los subtítulos sin que te salgan diálogos de escenas futuras.
- Si quieres, muestra el episodio que estás viendo en [Discord](#discord-rich-presence).
- Amplía tus vídeos con ArtCNN, Anime4K, FSR, NIS o SGSR. [Compara los resultados de 1080p a 4K](#escalado).
- Suaviza el movimiento con [Lossless Scaling](https://store.steampowered.com/app/993090/) si lo tienes instalado. [Compara 24, 96 y 120 fps](#modo-fluido).

![Biblioteca de ejemplo de Candyplay con el episodio actual y las series en curso](.github/assets/candyplay.png)

## Instalación

1. Descarga el archivo que termina en `-setup.exe` de la [última versión](https://github.com/Saicooh/candyplay/releases/latest) y ábrelo. Necesitas Windows 10 u 11 de 64 bits.
2. Windows puede avisarte de que no reconoce la aplicación, porque el instalador no está firmado con un certificado de pago. Elige **Más información → Ejecutar de todas formas**.
3. Abre Candyplay y arrastra un vídeo a la ventana, o elige **Añadir carpeta** para importar una serie completa.

La descarga ocupa unos 21 MB y, ya instalado, 65 MB. El reproductor va incluido, así que no necesitas mpv ni códecs.

Cuando haya una versión nueva aparecerá el botón **Actualizar** en la barra lateral. Candyplay lo comprueba en GitHub al abrirse y puedes desactivarlo en **Ajustes → Biblioteca**.

## Modo Fluido

El modo Fluido crea imágenes intermedias entre los fotogramas del vídeo. Se activa en **Ajustes → Reproducción → Modo de imagen** o con la tecla `I` durante el vídeo.

### Velocidad normal · 24 vs. 120 fps

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>Sigue las líneas de la fachada durante la pelea. Ambos lados van a 1×, con el original a 24 fps a la izquierda y LSFG 4 a 120 fps a la derecha.<br>Para ver los 120 fps, usa una pantalla configurada a 120 Hz o más.</sub></p>

### Media velocidad · 24 vs. 96 fps

![La cámara se acerca a Gojo mientras camina por el patio. Las líneas del suelo avanzan a saltos a la izquierda y con más fluidez a la derecha.](.github/assets/motion.webp)

<p align="center"><sub>Sigue las líneas del suelo mientras la cámara se acerca. A la izquierda, el original a 24 fps. A la derecha, 96 fps con LSFG 4.<br>El WebP reproduce ambos lados a media velocidad (12 y 48 fps) para que se aprecien los fotogramas intermedios.</sub></p>

Si tienes Lossless Scaling en Steam, Candyplay lo encuentra solo y genera con él una imagen para cada refresco de la pantalla. No hace falta abrirlo ni configurarlo. Sin él, con vídeos HDR o si la tarjeta gráfica no llega, se usa la interpolación de mpv.

Candyplay lee los archivos de Lossless Scaling donde están instalados y no los copia. En **Ajustes → Reproducción → Escalado y fluidez** puedes elegir entre LSFG 4, LSFG 3.1 y LSFG 3.1 ligero, o dejar de usarlo. Para compararlos con la misma escena, pulsa `R` durante el vídeo.

Con **Mostrar FPS**, en esa misma sección, verás en una esquina los fotogramas por segundo del vídeo y los que se muestran, por ejemplo 24 / 240.

## Escalado

![Un recuadro señala el ojo de Gojo. A la derecha, el mismo detalle alterna entre el escalado Normal, FSR 1 y ArtCNN.](.github/assets/upscaling.webp)

<p align="center"><sub>Fíjate en las pestañas de Gojo. El detalle de la derecha alterna entre Normal, FSR 1 y ArtCNN (Nítido).<br>Los tres usan el mismo fotograma del opening de Jujutsu Kaisen, escalado de 1080p a 4K.</sub></p>

- Definido y Nítido usan [ArtCNN](https://github.com/Artoriuz/ArtCNN) al ampliar el ancho y el alto más de un 30 %, por ejemplo de 1080p a 1440p o 4K.
- FSR, NIS y SGSR amplían la imagen con algoritmos de AMD, NVIDIA y Qualcomm. No hace falta una tarjeta gráfica de su marca.
- [Anime4K](https://github.com/bloc97/Anime4K) puede retocar los trazos incluso si reproduces un vídeo de 1080p en una pantalla de 1080p. El modo C solo actúa al ampliar.

Se cambia en **Ajustes → Reproducción → Escalado y fluidez** o, durante el vídeo, en **Más opciones → Escalado**. Ahí están también las opciones de cada uno, como la nitidez de FSR o el modo de Anime4K.

La primera vez que uses un escalador, Candyplay tardará unos segundos en prepararlo. Si la tarjeta gráfica no llega a tiempo, vuelve al escalado normal.

## Discord Rich Presence

1. Abre Discord de escritorio y permite compartir tu actividad en sus ajustes de privacidad.
2. En Candyplay, activa **Ajustes → Reproducción → Mostrar lo que veo en Discord**.
3. Pulsa **Probar conexión** para comprobar que Discord responde sin publicar nada. Guarda los cambios y reproduce un episodio.

En tu perfil verás el título de la serie y debajo `S2E5 · Nombre del episodio`. Si falta el nombre o está oculto por **Ocultar spoilers**, verás solo `S2E5`. Las películas muestran el año cuando se conoce. La portada incluye un icono de reproducción o pausa. Pasa el cursor sobre él para ver la resolución del vídeo. Al pausar, desaparece la barra de progreso y se conservan las dos líneas.

Cuando hay una ficha en AniList o TMDB, Candyplay puede mostrar su portada pública y un botón para abrirla. Si falta la portada, aparece el logo de Candyplay.

La opción viene desactivada. Durante el vídeo puedes desmarcar **Más opciones → Mostrar en Discord** para ocultar la actividad hasta que vuelvas a la biblioteca y seguir guardando tu progreso.

**Reproducir sin historial** y los vídeos por identificar quedan fuera de Discord. Candyplay retira la actividad al terminar o cerrar el vídeo. No sube capturas, portadas locales ni rutas de archivos.

## Privacidad

Tus vídeos y tu historial se quedan en tu equipo. Candyplay envía los títulos de las series a AniList y, si lo configuras, a TMDB para buscar portadas y sinopsis. Al buscar actualizaciones solo consulta en GitHub cuál es la última versión. Solo comparte la reproducción actual si activas [Discord Rich Presence](#discord-rich-presence).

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

Las comparaciones no incluyen audio. La licencia GPL de Candyplay no cubre las imágenes de estas series.

- [Saiki Kusuo no Ψ-nan](https://www.saikikusuo.com/season1/), temporada 1, episodio 1. © 麻生周一／集英社・PK学園
- [«Ao no Sumika», primer opening de la segunda temporada de Jujutsu Kaisen](https://jujutsukaisen.jp/news/20230707_02.php), publicado por TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
