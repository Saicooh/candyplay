# Candyplay para Windows · 0.1.0

Biblioteca local de anime con Tauri, Svelte, SQLite y mpv. Esta primera versión está preparada para probar el flujo de ver episodios en Windows x64.

## Empezar

Abre [Candyplay.exe](build/Candyplay/Candyplay.exe). Conserva el ejecutable junto a WebView2Loader.dll y la carpeta mpv. No necesita un servidor web, Node o Rust para reproducir vídeos. La interfaz usa el entorno WebView2 de Windows.

- Usa **Abrir archivo** para reproducir un vídeo o arrástralo a la ventana. Si eliges varios vídeos se añaden a la biblioteca.
- **Añadir carpeta** cuenta las series y los episodios antes de añadirlos y permite dejar fuera las subcarpetas. En **Carpetas** puedes actualizar el índice, reintentar una conexión o cambiar la ubicación de una carpeta que se movió, sin perder el progreso. Quitar una carpeta elimina sus registros y su progreso de Candyplay. No borra los archivos del disco.
- **Explorar biblioteca de ejemplo** muestra las doce series de la demostración sin añadirlas a la biblioteca real. Para salir, pulsa la X junto a **Ejemplo**. La demostración solo contiene imágenes y datos de muestra.
- Selecciona una portada para abrir la temporada. El menú de cada episodio permite cambiar las pistas, ver los detalles, marcarlo como visto, abrir su carpeta, corregir la serie y el número, volver a vincular el archivo o quitarlo de la biblioteca.
- El menú **···** de la serie permite ponerla en pausa, buscar la introducción y los créditos, elegir una portada, cambiarle el nombre o indicar cuántos episodios tiene la temporada. Una serie en pausa sale de **En curso**, conserva el minuto y vuelve al reproducirla. Si le pones el nombre de otra serie, las dos se unen.
- **Añadir a la cola** reúne episodios de distintas series. La cola se ordena desde la cabecera y se vacía al cerrar Candyplay.
- **Ocultar spoilers** esconde el nombre del archivo y la imagen de los episodios que no has empezado. **Revelar detalles** los muestra de uno en uno.
- La búsqueda encuentra series, episodios, archivos y carpetas. La biblioteca se puede ver como cuadrícula o como lista, y las flechas recorren las portadas.
- **Ajustes → Apariencia** permite elegir Claro (Sakura), Oscuro (Medianoche) o Sistema. El reproductor tiene cuatro skins (Medianoche, Sakura, Candy Pop y Manga) y puede seguir el tema de la aplicación. También puedes elegir qué botones muestra y en qué orden. Los cambios se ven al momento y se conservan al pulsar **Guardar cambios**.

## Archivos y progreso

La detección reconoce nombres como `Frieren S02E07.mkv`, `Frieren - 07.mkv`, `Frieren 2nd Season - 07.mkv` o `Frieren/Temporada 2/07.mp4`. Los OVA y especiales se guardan aparte, como temporada 0. Si el nombre no indica la serie, como `T02E09.mkv` en una carpeta de descargas, el archivo queda en **Carpetas → Por identificar** hasta que elijas a qué episodio corresponde. Los vídeos no se renombran ni se mueven.

Si tienes varios archivos del mismo episodio, comparten una fila y el progreso. Candyplay abre el último que viste y sigue con los de la misma carpeta. **Elegir versión** permite cambiar. Si las dos versiones duran distinto, por ejemplo porque una tiene un resumen al principio, Candyplay busca en la nueva el mismo momento comparando el sonido. Cuando no lo encuentra, pregunta por dónde seguir.

Cuando los episodios se numeran desde el principio de la serie, **Editar serie y número → Aplicar también a los siguientes** los pasa a la temporada que corresponde, también a los que lleguen después. Si has indicado el total de la temporada, la ficha avisa al encontrar un número mayor.

La duración y las pistas del episodio actual se leen al abrir la ficha de la serie, y las demás al reproducir o al ver sus detalles. Tras copiar episodios nuevos, pulsa **Actualizar** en Carpetas. Si sustituyes un archivo por otra versión del mismo episodio, se conserva su progreso.

Las doce series del ejemplo tienen portadas integradas. Para otros títulos puedes colocar junto al vídeo una imagen con el mismo nombre base, o un archivo llamado `poster`, `cover` o `folder`, también en la carpeta de la serie. Con **Elegir portada** puedes usar cualquier otra imagen. Admite JPG, JPEG, PNG y WebP de menos de 20 MB. Si no hay una portada, se usa el título. Los títulos de tu biblioteca no se envían a ningún servicio de metadatos.

El índice, el historial y las preferencias de pistas por serie están en `%LOCALAPPDATA%\cl.jesscandy.candyplay\library.sqlite`. La carpeta `shaders` del mismo lugar guarda los modelos de escalado ya preparados y se puede borrar. La variable `CANDYPLAY_DATA_DIR` permite usar otro directorio para pruebas. Los ajustes generales se guardan en el almacenamiento local de la ventana WebView2.

En **Historial** puedes guardar una copia del progreso y restaurarla en otro equipo. Antes de cambiar nada se muestra cuántos episodios recuperarán su progreso, y qué se hará con los que tengan uno distinto. La copia no incluye vídeos ni portadas. **Reproducir sin historial** abre un episodio sin guardar la posición ni la fecha, y **Quitar del historial** oculta una entrada sin borrar su progreso.

## Reproductor

Candyplay abre un proceso mpv con sus propios controles Lua y oculta la biblioteca cuando el archivo está listo. Al salir se restaura la biblioteca. Las preferencias de pista se aplican por idioma y nombre, y las pistas de carteles y canciones no desplazan a los diálogos. Si dos pistas de subtítulos no se distinguen por el nombre, el panel **Pistas** permite probarlas. Desde ahí también se añaden subtítulos externos. 

**Saltar introducción**, **Saltar créditos** y **Saltar avance** aparecen cuando el archivo tiene un capítulo reconocible, y el salto se puede deshacer durante 8 segundos. Cada bloque de créditos se salta por separado, así que una escena que venga después se ve completa. La tecla K permite fijar dónde empiezan y terminan la introducción y los créditos en ese archivo.

Si los archivos no traen capítulos, **··· → Introducción y créditos** compara el sonido de los episodios de la temporada y encuentra las canciones que se repiten. Se necesitan al menos dos episodios, y a partir de tres solo se acepta lo que coincide en dos o más, para no confundir un resumen con una canción. Todo ocurre en tu equipo y los archivos no cambian. Al añadir episodios, vuelve a buscar y solo se leerán los nuevos y sus vecinos.

**Buscar una frase** (P) encuentra lo que se ha dicho en los subtítulos hasta donde has llegado. Las frases posteriores no aparecen. **Repetir la última frase** (A) vuelve un segundo antes de ella, y si se pulsa otra vez pasa a la anterior. Con archivos en red solo se buscan las frases oídas en esta sesión, para no leer el vídeo entero. Los subtítulos en imagen no se pueden buscar.

En **Pistas**, **Sincronía** adelanta o retrasa los subtítulos de un archivo. Después de ajustarla se puede usar en todos los del mismo grupo dentro de la serie.

La lista lateral muestra la cola y los episodios de la temporada. Los vídeos que se sueltan sobre el reproductor pasan a la cola. Al señalar la línea de tiempo aparece una miniatura. Con archivos en red solo se muestra si lo activas en Ajustes, y la línea de tiempo distingue lo que ya se ha leído.

**Marcar un defecto** guarda el momento y el modo de imagen. Los defectos aparecen en los detalles del episodio, desde donde se puede volver a ese punto. La ventana flotante mantiene el vídeo sobre las demás ventanas y vuelve a su tamaño con Esc.

Con **Reproducir el siguiente episodio** activado, al terminar aparece una cuenta atrás de 8 segundos que se puede cancelar. Si falta un episodio en medio, el reproductor lo avisa y espera tu confirmación. Si el vídeo se corta antes del final, ofrece reintentar desde el mismo punto y no lo marca como visto. Volver a ver un episodio terminado no borra su marca.

| Tecla | Acción |
| --- | --- |
| Ctrl + K / Ctrl + O / Ctrl + Mayús + O | Buscar, abrir un vídeo o añadir una carpeta |
| Espacio / ← / → | Pausar, retroceder o avanzar |
| ↑ / ↓ | Subir o bajar el volumen |
| M | Silenciar |
| S | Abrir las pistas de audio y subtítulos |
| N | Pasar al siguiente episodio disponible de la serie |
| L | Abrir la lista de episodios y la cola |
| O / K | Saltar la introducción o los créditos, o deshacerlo, y marcar dónde están |
| P / A | Buscar una frase o repetir la última |
| C / B | Guardar el fotograma en Imágenes\Candyplay o marcar un defecto |
| T | Mostrar el tiempo y lo que queda |
| W | Ventana flotante |
| I | Alternar Original y Fluido durante la reproducción |
| R | Comparar los diez segundos anteriores en Original y Fluido |
| E | Alternar el escalado de vídeos pequeños |
| H / D / F1 | Ocultar los controles, ver el diagnóstico o la ayuda |
| F / Esc / Q | Pantalla completa, cerrar el panel o volver a la biblioteca |

Tab recorre los controles del reproductor e Intro los activa. Las teclas se pueden cambiar en **Ajustes → Atajos**, salvo Tab, Intro y Esc. Los botones multimedia del teclado y los auriculares funcionan aunque la ventana no tenga el foco. En **Ajustes → Reproducción** se elige si siguiente y anterior cambian de episodio, saltan unos segundos o no hacen nada.

Con un lector de pantalla abierto, el reproductor anuncia en el título de la ventana el control que tiene el foco, las pistas elegidas y el tiempo al saltar. También se puede activar en Ajustes.

**Fluido** usa la interpolación temporal de mpv con sincronización con la pantalla. Si no se puede activar, el vídeo sigue en Original y el reproductor indica el motivo.

El **escalado** mejora los vídeos más pequeños que la pantalla. **Normal** es el de mpv, **Definido** marca mejor las líneas y **Nítido** además compensa los vídeos algo borrosos. Los dos últimos usan [ArtCNN](https://github.com/Artoriuz/ArtCNN), se notan sobre todo en 480p y no hacen nada si el vídeo se amplía menos de 1,3 veces. Se elige para todo en **Ajustes → Reproducción** o para una serie en **Más opciones → Escalado**. La primera vez, la tarjeta gráfica tiene que preparar el modelo. Tarda unos segundos y el vídeo sigue mientras tanto. Si después no llega a tiempo, el reproductor vuelve a Normal y lo avisa.

**Ajustes → Reproducción → Ajustar la imagen a este equipo** mide cuánto tarda la tarjeta gráfica con cada escalado, mira la frecuencia de la pantalla y recomienda los dos ajustes. No cambia nada hasta que lo aceptas y guardas.

La integración de LSFG, la consulta automática de metadatos y el instalador firmado quedan pendientes. Una carpeta de red tiene que estar accesible desde Windows. La prueba de desconexión se hizo con una carpeta temporal local.

## Desarrollo

El proyecto usa Rust estable, Node.js con npm, Tauri 2 y Svelte 5. Se probó con Node 26 y Rust para Windows GNU x64. Si MinGW no está en PATH, puedes apuntar `CANDYPLAY_MINGW_BIN` a su directorio bin. En este equipo la ruta está en `.tools/mingw-bin.txt` y solo se aplica al proceso de compilación.

```powershell
npm.cmd ci
npm.cmd run desktop
```

| Carpeta | Contenido |
| --- | --- |
| `src/lib` | Lógica sin interfaz: series, títulos, pistas, ajustes y atajos |
| `src/state` y `src/commands` | Lo que se está viendo y lo que se puede hacer |
| `src/pages`, `src/dialogs`, `src/settings`, `src/parts` y `src/shell` | Pantallas, diálogos y piezas compartidas |
| `src/styles` | Estilos por zona. El orden de `index.css` importa |
| `src-tauri/src/catalog` | Biblioteca: nombres, búsqueda de archivos y cambios |
| `src-tauri/src/sound` | Huella del sonido: canciones que se repiten y el mismo momento en otra versión |
| `src-tauri/src/player` | Proceso de mpv y lo que se guarda al terminar |
| `src-tauri/src/player/lua` | Controles del reproductor. `player.lua` los reúne |
| `src-tauri/src/player/shaders` | Modelos de escalado de ArtCNN 1.6.2, con licencia MIT en cada archivo |

En una copia nueva, los scripts de desarrollo y compilación descargan los recursos de ejemplo de [Frieren](https://frieren-anime.jp/) y [MyAnimeList](https://myanimelist.net/) y la compilación de [mpv para Windows](https://mpv.io/installation/). Las URLs y sumas SHA-256 están en [art.json](scripts/art.json) y [build.ps1](scripts/build.ps1). Se necesita curl y una versión de tar compatible con 7z para la primera descarga. Los recursos locales y binarios no se incluyen en Git. Esta carpeta está preparada para uso personal. Antes de distribuirla hay que revisar los derechos sobre las ilustraciones y los requisitos de redistribución de los componentes de terceros.

```powershell
npm.cmd test
npm.cmd run check
cargo test --release --manifest-path src-tauri/Cargo.toml
npm.cmd run release
```

El último comando compila la interfaz, la incorpora al ejecutable y prepara `build/Candyplay`. Cierra la copia que vayas a sustituir antes de recompilar. La vista web de Vite por sí sola permite revisar la interfaz y el ejemplo. Las funciones de archivos y reproducción requieren la aplicación de escritorio.
