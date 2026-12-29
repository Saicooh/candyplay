<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Descargar para Windows</b></a> · <a href="README.md">English</a></p>

Candyplay agrupa tus vídeos por serie y temporada sin mover ni renombrar los archivos. Desde **Inicio**, pulsa **Continuar** para retomar el episodio donde lo dejaste.

![Inicio de Candyplay con el episodio actual y las series en curso](.github/assets/candyplay.png)

## Tu biblioteca

La primera vez que abras Candyplay con la biblioteca vacía, el tutorial te mostrará cómo añadir una carpeta, continuar un episodio y guardar un anime para después. Puedes repetirlo en **Ajustes → Acerca de → Ver tutorial**.

En **Inicio**, el banner permite retomar una serie y **Seguir viendo** reúne las demás series en curso. Pulsa la miniatura para reproducir o el título para ver los episodios. Si quedan 30 segundos o menos y tienes el siguiente episodio, puedes saltar a él desde el banner.

**Explorar** usa la búsqueda de AniList. Escribe un título y pulsa **Enter**, o elige una temporada, un género o el ranking. Abre una ficha para ver tus episodios. Si Candyplay no encuentra ninguno, pulsa **Añadir carpeta** y elige dónde guardas los vídeos. También puedes guardar el anime en **Pendientes**, una lista local independiente de las cuentas conectadas.

En **Explorar → Ranking** puedes cambiar entre **AniList** y **MyAnimeList** sin iniciar sesión. Cada fuente muestra sus propios puestos y notas. AniList permite filtrar por género y MyAnimeList por formato (series de TV, películas, OVA o especiales).

**Calendario** muestra las emisiones de AniList en tu zona horaria. Cambia entre **Semana** y **Mes** sin perder el día seleccionado. En la vista mensual, pulsa el nombre del mes para elegir otro y luego el año para cambiar de década. Pulsa **Hoy** para volver a la fecha actual. La emisión no indica que el archivo esté disponible.

Si una consulta tarda más de cinco segundos, puedes esperar o pulsar **Reintentar**. Desactivar la consulta automática de fichas en **Ajustes → Biblioteca** también desactiva las novedades de Inicio.

- Filtra tus series por estado en **Biblioteca** o pulsa `Ctrl+K` para buscar por título, archivo o carpeta.
- Abre una serie para ver tu progreso por temporada. Con **Ocultar spoilers**, Candyplay esconde los títulos y las imágenes de los episodios que aún no has empezado.
- Para usar tus propias imágenes, guarda `poster.jpg`, `banner.jpg` o `logo.png` en la carpeta de los vídeos. Candyplay las mostrará en lugar de las descargadas.
- Si tienes varias versiones del mismo episodio, puedes cambiar de una a otra sin perder el progreso.
- En **Historial** puedes consultar lo que viste y guardar o restaurar una copia de tu progreso.

## Mientras ves un episodio

Pulsa `S` para elegir el audio y los subtítulos. Con **Recordar para esta serie**, Candyplay conserva tu elección para los siguientes episodios.

En **Más opciones → Velocidad**, arrastra el deslizador entre **0,5× y 2×** o selecciona **1×** para volver a la velocidad normal. Los botones **−** y **+** y la rueda del ratón cambian la velocidad en pasos de 0,05×. Para ajustar de 0,01× en 0,01×, pulsa `Tab` al abrir el panel y usa las flechas. Puedes guardar la velocidad inicial en **Ajustes → Reproducción**.

| Tecla | Acción                                                                  |
| ----- | ----------------------------------------------------------------------- |
| `O`   | Saltar la introducción o los créditos cuando Candyplay los detecte.     |
| `A`   | Volver a escuchar la última frase subtitulada.                          |
| `P`   | Buscar una frase en los subtítulos sin ver diálogos de escenas futuras. |
| `L`   | Abrir la lista de episodios y la cola de reproducción.                  |
| `F1`  | Ver los atajos del reproductor.                                         |

<details>
<summary>Ajustes de imagen y comparativas de fluidez y escalado</summary>

### Modo Fluido

En **Ajustes → Imagen y rendimiento** puedes elegir el modo de imagen y activar el contador de FPS. En el reproductor, el contador indica si estás usando Original, mpv o Lossless Scaling.

Pulsa `I` para alternar entre Original y Fluido. Con `R` puedes repetir los últimos diez segundos en el otro modo para ver la diferencia.

[Lossless Scaling](https://store.steampowered.com/app/993090/) es opcional. Si lo instalaste desde Steam, Candyplay lo usa automáticamente cuando es compatible.

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>A velocidad normal, 24 fps a la izquierda y 120 fps a la derecha con Lossless Scaling. Para ver los 120 fps necesitas una pantalla configurada a 120 Hz o más.</sub></p>

![Al acercarse la cámara a Gojo, las líneas del suelo avanzan a saltos a la izquierda y con más fluidez a la derecha.](.github/assets/motion.webp)

<p align="center"><sub>A media velocidad se aprecia mejor la diferencia entre 24 fps (izquierda) y 96 fps (derecha).</sub></p>

### Escalado

Abre **Más opciones → Imagen y rendimiento → Escalado** mientras ves un episodio. Al ampliar un vídeo de 720p, **Definido** recupera las líneas finas y **Nítido** las marca más. Ambos usan [ArtCNN](https://github.com/Artoriuz/ArtCNN).

![El detalle del ojo de Gojo alterna entre el escalado normal, FSR 1 y ArtCNN.](.github/assets/upscaling.webp)

<p align="center"><sub>Fíjate en las pestañas de Gojo al pasar de 1080p a 4K con Normal, FSR 1 y Nítido.</sub></p>

[Anime4K](https://github.com/bloc97/Anime4K) puede afinar los trazos incluso cuando el vídeo y la pantalla tienen la misma resolución.

![El pelo y la montura de las gafas de Saiki se ven más definidos con Anime4K, a la derecha.](.github/assets/comparison.webp)

<p align="center"><sub>De 720p a 4K. Escalado normal a la izquierda y Anime4K a la derecha.</sub></p>

</details>

## Instalación

Necesitas Windows 10 u 11 de 64 bits. El reproductor viene incluido.

1. Descarga el archivo que termina en `-setup.exe` de la [última versión](https://github.com/Saicooh/candyplay/releases/latest) y ábrelo.
2. Si Windows no reconoce la aplicación, comprueba que el instalador viene de la página oficial de Candyplay antes de elegir **Más información → Ejecutar de todas formas**.
3. Abre Candyplay y arrastra un vídeo a la ventana o pulsa **Añadir carpeta** para importar una serie completa.

Para explorar Candyplay antes de añadir tus vídeos, elige **Ver biblioteca de ejemplo** en la pantalla de bienvenida.

Puedes cambiar entre español e inglés en **Ajustes → Apariencia**.

A partir de la versión 0.6.0 puedes comprobar con [GitHub CLI](https://cli.github.com/) que GitHub compiló el instalador a partir de este repositorio:

```powershell
gh attestation verify <instalador> --repo Saicooh/candyplay
```

## Integraciones opcionales

### MyAnimeList y AniList

Candyplay actualiza las listas que conectes cuando terminas un episodio nuevo. Si la plataforma conoce el total de episodios, Candyplay marca la serie como completada al terminar el último.

En **Ajustes → Integraciones → Sincronizar progreso**, pulsa **Iniciar sesión con MyAnimeList** o **Iniciar sesión con AniList**. Autoriza a Candyplay en el navegador y vuelve al reproductor. Puedes conectar ambas cuentas.

<details>
<summary>Cómo funciona la sincronización y cómo resolver problemas</summary>

Si te saltas el episodio 6 y terminas el 7, la lista mostrará 7 episodios vistos. Si ya ibas por el 8, conservarás ese avance.

Candyplay no importa tu lista ni sube tu historial anterior. Las repeticiones y los episodios que marcas manualmente como vistos no cuentan.

Si ves un episodio sin conexión, Candyplay vuelve a intentarlo cuando recuperas la conexión. Cada cuenta tiene sus propios envíos pendientes. **Desconectar** descarta los de esa cuenta y conserva los cambios que ya aparecen en la lista.

**Si una temporada no se actualiza**

En **Ajustes → Integraciones**, selecciona la temporada pendiente y elige la ficha de AniList que corresponda. Comprueba que la numeración de los episodios coincida con la de la plataforma.

Candyplay omite los especiales de la temporada 0, los vídeos sin identificar y las temporadas con **Solo archivos locales**.

Si caduca el permiso de AniList, pulsa **Renovar permiso** y autoriza de nuevo la misma cuenta para conservar los envíos pendientes.

**Desconectar** borra el permiso guardado en tu equipo. Para retirarlo también en AniList o MyAnimeList, quita Candyplay en los ajustes de esa cuenta.

</details>

### Discord Rich Presence

Por defecto, Candyplay no comparte lo que ves. Si quieres mostrarlo en tu perfil, permite compartir tu actividad en Discord de escritorio. En Candyplay, activa **Ajustes → Integraciones → Mostrar lo que veo en Discord** y guarda los cambios.

Debajo del nombre de la serie verás `S2E5 · Nombre del episodio`. Si activas **Ocultar spoilers** o falta el título, solo aparecerá `S2E5`. Los vídeos sin ficha en AniList o TMDB aparecen como "Watching a video".

Activa **Ocultar actividad al pausar** en **Ajustes → Integraciones** si quieres que la serie desaparezca de Discord mientras el vídeo está en pausa. Volverá a mostrarse al reanudarlo.

Desmarca **Más opciones → Mostrar en Discord** para ocultar tu actividad hasta que vuelvas a la biblioteca. Candyplay seguirá guardando tu progreso.

## Privacidad

Tus vídeos y las rutas de los archivos se quedan en tu equipo. Para buscar portadas y sinopsis, Candyplay lee el título en el nombre del archivo o de la carpeta y lo envía a AniList y, si lo configuras, a TMDB. También lo hace con los vídeos que no son anime.

Al elegir el ranking de MyAnimeList, Candyplay solicita la página y el formato seleccionados sin usar tu cuenta. Al abrir una ficha, consulta el identificador de MyAnimeList en AniList para añadir el tráiler y los personajes cuando estén disponibles.

En **Ajustes → Biblioteca** puedes desactivar **Buscar fichas automáticamente** o añadir tu [token de lectura de TMDB](https://developer.themoviedb.org/docs/authentication-application). Encontrarás la versión y las actualizaciones en **Ajustes → Acerca de**.

Candyplay envía el identificador del anime, el número de episodios vistos y el estado de la serie a cada [lista que conectes](#myanimelist-y-anilist). Las credenciales se guardan en el Administrador de credenciales de Windows.

Con **Reproducir sin historial**, el episodio no aparece en [Discord](#discord-rich-presence) ni en los controles multimedia de Windows, y tampoco cuenta para MyAnimeList o AniList.

<details>
<summary>Compilación, pruebas y traducciones</summary>

Necesitas Node.js con npm y las [herramientas de Tauri para Windows](https://v2.tauri.app/start/prerequisites/). Ejecuta estos comandos en PowerShell desde la carpeta del proyecto.

```powershell
npm.cmd ci
npm.cmd run release
```

La aplicación queda en `build\Candyplay` y el instalador en `build`.

La primera compilación de [mpv](https://mpv.io/) usa [este script](scripts/mpv/build.sh) y ocupa unos 3 GB en `.tools`. Evita espacios y acentos en la ruta del proyecto. Si la compilación local falla, se descarga una versión de mpv sin soporte para Lossless Scaling.

Abre Candyplay en modo de desarrollo con `npm.cmd run desktop`.

**Pruebas**

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

**Traducciones**

Traduce una copia de [`locales/en.json`](locales/en.json) y guárdala con el código del idioma, por ejemplo `locales/fr.json`. `npm.cmd test` te avisa si falta algún texto.

**Publicación**

Para incluir el inicio de sesión, registra cada cliente una vez y configura su identificador público como secreto de GitHub Actions. El ranking de MyAnimeList también usa `CANDYPLAY_MAL_CLIENT_ID`.

| Cliente | Dirección de retorno | Secreto de GitHub Actions |
| --- | --- | --- |
| MyAnimeList (tipo `other`) | `http://127.0.0.1:52841/callback` | `CANDYPLAY_MAL_CLIENT_ID` |
| [AniList](https://anilist.co/settings/developer) | `http://127.0.0.1:52842/callback` | `CANDYPLAY_ANILIST_CLIENT_ID` |

En local, usa las variables de entorno del mismo nombre o la sección `[env]` de `.cargo/config.toml`. Nunca incluyas el Client Secret ni tokens personales en la compilación.

Para publicar una versión, actualiza la versión en npm y Cargo, añade las novedades a [CHANGELOG.md](CHANGELOG.md) y sube la etiqueta correspondiente, por ejemplo `v0.3.0`. GitHub compila y publica el instalador. Guarda la clave que firma las actualizaciones como `TAURI_SIGNING_PRIVATE_KEY` en un entorno `release` que solo acepte etiquetas `v*` y requiera tu aprobación. No dejes una copia en los secretos del repositorio.

</details>

## Licencia

Candyplay es software libre con licencia [GPL-3.0](LICENSE). Encontrarás las licencias de mpv, FFmpeg y los demás componentes en `mpv\licencias` y `licencias.txt`.

Las comparaciones no tienen audio. La GPL de Candyplay no cubre las imágenes de estas series.

- [Saiki Kusuo no Ψ-nan](https://www.saikikusuo.com/season1/), temporada 1, episodio 1. © 麻生周一／集英社・PK学園
- [«Ao no Sumika», primer opening de la segunda temporada de Jujutsu Kaisen](https://jujutsukaisen.jp/news/20230707_02.php), publicado por TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
