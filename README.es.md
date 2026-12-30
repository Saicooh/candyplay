<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Descargar para Windows</b></a> &emsp; <a href="docs/es/guide.md">Guía</a> &emsp; <a href="README.md">English</a></p>

Candyplay agrupa los vídeos de tu PC por serie y temporada sin moverlos ni renombrarlos. Busca portadas y sinopsis, recuerda dónde te quedaste e incluye su propio reproductor, basado en [mpv](https://mpv.io/).

![Inicio de Candyplay con un episodio de Frieren listo para continuar, otras series en curso y las emisiones de hoy](.github/assets/candyplay.es.webp)

## Qué puedes hacer

### Biblioteca

- Tus vídeos se agrupan por serie y temporada. Las distintas versiones de un episodio comparten el mismo progreso.
- Retoma cualquier serie donde la dejaste o pulsa `Ctrl+K` para buscar por título, archivo o carpeta.
- Añade carpetas de tu PC o de tu red. Si una se desconecta, Candyplay conserva tu progreso.
- Si una serie no se identifica bien, puedes cambiar su ficha, corregir la numeración o unirla con otra. Tus archivos no cambian.
- Guarda una copia de tu historial y restáurala cuando la necesites.

### Reproductor

- Salta la introducción y los créditos. Candyplay usa los capítulos del vídeo o, si se lo pides, compara el audio de varios episodios para encontrarlos. También puedes marcarlos tú.
- Busca en los subtítulos hasta la escena en la que vas o repite la última frase.
- Conserva el audio y los subtítulos que elijas para cada serie. También puedes cargar archivos de subtítulos y ajustar su sincronía.
- Pon episodios en cola, usa la ventana flotante, cambia la velocidad entre 0,5× y 2× y guarda fotogramas como imágenes.
- **Ocultar spoilers** esconde títulos e imágenes de episodios posteriores al último que empezaste. **Reproducir sin historial** no guarda tu progreso ni comparte el episodio.
- Filtra el relleno y los resúmenes, corrige etiquetas y consulta cuántos episodios principales te quedan. Los avisos de **Inicio** continúan al cambiar de temporada.

### Ver en grupo

- Crea una sala y pasa el código a los demás.
- Cada persona abre su archivo. Las pausas, los saltos y los cambios de episodio llegan a todos.
- Chatea y reacciona sin salir del vídeo.

### Descubrir y llevar la cuenta

- Explora anime por temporada, género o ranking, lee la sinopsis y abre el tráiler. No necesitas una cuenta.
- Consulta qué se emite cada día en tu zona horaria y guarda anime para después en **Pendientes**.
- Conecta MyAnimeList o AniList y elige cuándo actualizar tus listas. En **Ajustes → Integraciones** puedes comparar el avance con tu biblioteca, importar episodios vistos y deshacer cambios de la sesión. También puedes mostrar en Discord lo que estás viendo.
- Abre **Sorpréndeme** y gira la ruleta para elegir entre las series de tu biblioteca que puedes reproducir ahora.

### A tu gusto

- Elige el tema claro u oscuro, un color de acento y uno de los cuatro estilos del reproductor.
- Decide qué botones aparecen en el reproductor, cambia los atajos y ajusta el aspecto de los subtítulos.

### Imagen

- Suaviza el movimiento con mpv o [Lossless Scaling](https://store.steampowered.com/app/993090/).
- Da más nitidez a los vídeos de baja resolución con [ArtCNN](https://github.com/Artoriuz/ArtCNN), [Anime4K](https://github.com/bloc97/Anime4K), FSR 1, NVIDIA Image Scaling o SGSR.
- Si no sabes qué aguanta tu PC, Candyplay puede probarlo en unos 30 segundos y recomendarte los ajustes.

![El pelo y la montura de las gafas de Saiki se ven más definidos con Anime4K, a la derecha.](.github/assets/comparison.webp)

<p align="center"><sub>De 720p a 4K. Escalado normal a la izquierda y Anime4K a la derecha. <a href="docs/es/picture.md">Ver más comparativas</a>.</sub></p>

## Instalación

Necesitas Windows 10 u 11 de 64 bits.

1. Descarga el archivo que termina en `-setup.exe` de la [última versión](https://github.com/Saicooh/candyplay/releases/latest) y ábrelo.
2. Si Windows no reconoce la aplicación, comprueba que el instalador viene de esa página antes de elegir **Más información → Ejecutar de todas formas**. También puedes [verificar el instalador](docs/es/guide.md#verificar-el-instalador).
3. Abre Candyplay y arrastra un vídeo a la ventana o pulsa **Añadir carpeta** para importar una serie completa.

Para echar un vistazo antes de añadir tus vídeos, elige **Ver biblioteca de ejemplo** en la pantalla de bienvenida. Candyplay está disponible en español e inglés.

## Documentación

- [Usar Candyplay](docs/es/guide.md): biblioteca, calendario, reproductor, atajos y personalización
- [Modo Fluido y escalado](docs/es/picture.md)
- [MyAnimeList, AniList y Discord](docs/es/integrations.md)
- [Compilar, probar y traducir](docs/es/development.md)
- [Cambios de cada versión](CHANGELOG.md)

Si algo no funciona o tienes una idea, [abre una incidencia](https://github.com/Saicooh/candyplay/issues).

## Privacidad

Tus vídeos y las rutas de los archivos se quedan en tu equipo. Para buscar portadas y sinopsis, Candyplay lee el título en el nombre del archivo o de la carpeta y lo envía a AniList y, si lo configuras, a TMDB. También lo hace con los vídeos que no son anime. Para indicar el relleno y los resúmenes, consulta las páginas públicas de la serie en MyAnimeList y AnimeFillerList. Puedes desactivarlo en **Ajustes → Biblioteca → Buscar fichas automáticamente**.

Si conectas MyAnimeList o AniList, Candyplay envía a esa plataforma el identificador del anime, el número de episodios vistos y el estado de la serie. Al empezar o terminar un anime por primera vez, también envía la fecha correspondiente si falta en tu lista. **Mis listas** consulta los datos de tu cuenta. Cuando guardas una edición también se envían la nota, las fechas, las repeticiones o los comentarios que hayas cambiado. Las credenciales se guardan en el Administrador de credenciales de Windows. Por defecto, Candyplay no comparte nada en Discord. Si activas las miniaturas de episodios, busca la serie en TVMaze. Candyplay solo sube un fotograma del vídeo a un servicio público si también activas **Subir un fotograma si no hay imagen**.

Al ver en grupo, Candyplay se conecta al servidor de la sala. Tu nombre, tu foto, los títulos y los mensajes viajan cifrados con una clave que sale de la invitación. El servidor sí ve tu dirección IP, el punto del vídeo y cuándo hace algo cada persona. [Aquí se explica cuánto protege](server/README.es.md#privacidad).

Con **Reproducir sin historial**, el episodio no aparece en Discord ni en los controles multimedia de Windows, y tampoco cuenta para MyAnimeList o AniList.

## Licencia

Candyplay es software libre con licencia [GPL-3.0](LICENSE). Las licencias de mpv, FFmpeg y los demás componentes están en la carpeta de la aplicación, en `mpv\licencias` y `licencias.txt`.

La GPL no cubre las imágenes de anime de las comparativas. Consulta los [créditos](docs/es/picture.md#créditos).

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
