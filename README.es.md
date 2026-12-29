<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Descargar para Windows</b></a> · <a href="docs/es/guide.md">Guía</a> · <a href="README.md">English</a></p>

Candyplay agrupa los vídeos de tu PC por serie y temporada sin moverlos ni renombrarlos. Busca portadas y sinopsis, recuerda dónde te quedaste e incluye su propio reproductor, basado en [mpv](https://mpv.io/).

![Inicio de Candyplay con un episodio de Frieren listo para continuar, otras series en curso y las emisiones de hoy](.github/assets/candyplay.es.webp)

## Qué puedes hacer

- Retomar cualquier serie donde la dejaste o pulsar `Ctrl+K` para buscar en tu biblioteca por título, archivo o carpeta.
- Consultar los rankings de AniList y MyAnimeList y ver en tu zona horaria cuándo se emiten los episodios nuevos. No necesitas una cuenta.
- Saltar la introducción y los créditos cuando Candyplay los detecte.
- Buscar una frase en los subtítulos o repetir la última. **Ocultar spoilers** esconde los títulos y las imágenes de los episodios que aún no has empezado.
- Suavizar el movimiento con mpv o [Lossless Scaling](https://store.steampowered.com/app/993090/) y dar más nitidez a los vídeos de baja resolución con [ArtCNN](https://github.com/Artoriuz/ArtCNN), [Anime4K](https://github.com/bloc97/Anime4K) o FSR 1.
- Actualizar tu progreso en MyAnimeList y AniList al terminar un episodio y mostrar en Discord lo que estás viendo. Ambas cosas son opcionales.

![El pelo y la montura de las gafas de Saiki se ven más definidos con Anime4K, a la derecha.](.github/assets/comparison.webp)

<p align="center"><sub>De 720p a 4K. Escalado normal a la izquierda y Anime4K a la derecha. <a href="docs/es/picture.md">Ver más comparativas</a>.</sub></p>

## Instalación

Necesitas Windows 10 u 11 de 64 bits.

1. Descarga el archivo que termina en `-setup.exe` de la [última versión](https://github.com/Saicooh/candyplay/releases/latest) y ábrelo.
2. Si Windows no reconoce la aplicación, comprueba que el instalador viene de esa página antes de elegir **Más información → Ejecutar de todas formas**. También puedes [verificar el instalador](docs/es/guide.md#verificar-el-instalador).
3. Abre Candyplay y arrastra un vídeo a la ventana o pulsa **Añadir carpeta** para importar una serie completa.

Para echar un vistazo antes de añadir tus vídeos, elige **Ver biblioteca de ejemplo** en la pantalla de bienvenida. Candyplay está disponible en español e inglés.

## Documentación

- [Usar Candyplay](docs/es/guide.md): biblioteca, calendario, reproductor y atajos
- [Modo Fluido y escalado](docs/es/picture.md)
- [MyAnimeList, AniList y Discord](docs/es/integrations.md)
- [Compilar, probar y traducir](docs/es/development.md)
- [Cambios de cada versión](CHANGELOG.md)

Si algo no funciona o tienes una idea, [abre una incidencia](https://github.com/Saicooh/candyplay/issues).

## Privacidad

Tus vídeos y las rutas de los archivos se quedan en tu equipo. Para buscar portadas y sinopsis, Candyplay lee el título en el nombre del archivo o de la carpeta y lo envía a AniList y, si lo configuras, a TMDB. También lo hace con los vídeos que no son anime. Puedes desactivarlo en **Ajustes → Biblioteca → Buscar fichas automáticamente**.

Si conectas MyAnimeList o AniList, Candyplay envía a esa plataforma el identificador del anime, el número de episodios vistos y el estado de la serie. Las credenciales se guardan en el Administrador de credenciales de Windows. Por defecto, Candyplay no comparte nada en Discord.

Con **Reproducir sin historial**, el episodio no aparece en Discord ni en los controles multimedia de Windows, y tampoco cuenta para MyAnimeList o AniList.

## Licencia

Candyplay es software libre con licencia [GPL-3.0](LICENSE). Las licencias de mpv, FFmpeg y los demás componentes están en la carpeta de la aplicación, en `mpv\licencias` y `licencias.txt`.

La GPL no cubre las imágenes de anime de las comparativas. Consulta los [créditos](docs/es/picture.md#créditos).

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
