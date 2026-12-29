# Candyplay

## 0.5.1 — 2026-12-29

### English

- **Calendar.** Switch between Week and Month while keeping the selected day. Select the month heading to browse months and years, then choose a day to see its schedule.
- Switch between **AniList** and **MyAnimeList** in **Explore → Top rated**. Each shows its own ranks and scores. Filter MyAnimeList by format without signing in.
- **Slow connections.** If a request takes more than five seconds, Home, Explore, Calendar and anime details offer a retry. A late response can no longer replace the results of a retry.
- **Local videos.** When an anime has no matching episodes in your library, select **Add folder** on its details page to import your videos.

### Español

- **Calendario.** Cambia entre Semana y Mes sin perder el día seleccionado. Pulsa el nombre del mes para navegar por meses y años y elige una fecha para consultar las emisiones.
- En **Explorar → Ranking** puedes elegir entre **AniList** y **MyAnimeList**. Cada fuente muestra sus propios puestos y notas. En MyAnimeList puedes filtrar por formato sin iniciar sesión.
- **Conexiones lentas.** Si una consulta tarda más de cinco segundos, puedes reintentarla en Inicio, Explorar, Calendario y las fichas de anime. Las respuestas tardías se descartan al reintentar.
- **Vídeos locales.** Si Candyplay no encuentra episodios de un anime en tu biblioteca, pulsa **Añadir carpeta** en la ficha para importar tus vídeos.

## 0.5.0 — 2026-12-28

### English

Download `Candyplay_0.5.0_x64-setup.exe` for 64-bit Windows 10 or 11.

- **Home.** Pick up where you left off in the banner and find your other series under **Continue watching**. If you have 30 seconds or less left and the next episode is on your PC, you can jump straight to it.
- **Explore.** Search AniList by title, browse by season or genre, and see what’s trending. Open an anime to read the synopsis, watch a trailer or find matching episodes in your library. **Plan to watch** saves your picks on this device only.
- **Calendar.** Check what airs today on Home or browse the week in your local time. AniList provides the schedules without requiring an account.
- **Hidden series.** Hide a series without deleting its files or losing your progress. Bring it back under **Library → Hidden**.
- **Smoother loading.** Posters, episode thumbnails and anime details keep their place while loading and fade in when ready. These transitions respect your reduced motion setting.

### Español

Descarga `Candyplay_0.5.0_x64-setup.exe` para Windows 10 u 11 de 64 bits.

- **Inicio.** Retoma el último episodio desde el banner y encuentra tus otras series en **Seguir viendo**. Si quedan 30 segundos o menos y tienes el siguiente episodio en tu equipo, puedes saltar directamente a él.
- **Explorar.** Busca por título en AniList, filtra por temporada o género y descubre las tendencias. Abre una ficha para leer la sinopsis, ver el tráiler o encontrar los episodios de tu biblioteca. La lista de **Pendientes** se guarda solo en este equipo.
- **Calendario.** Consulta qué se emite hoy en Inicio o revisa la semana en tu hora local. Puedes ver los horarios de AniList sin iniciar sesión.
- **Series ocultas.** Oculta una serie sin borrar sus archivos ni perder el progreso. Puedes recuperarla en **Biblioteca → Ocultas**.
- **Carga más suave.** Las portadas, las miniaturas y las fichas conservan su espacio mientras cargan y aparecen gradualmente cuando están listas. Las transiciones respetan tu preferencia de reducir el movimiento.

[All changes / Todos los cambios](https://github.com/Saicooh/candyplay/compare/v0.4.0...v0.5.0)

## 0.4.0 — 2026-12-28

### English

Download `Candyplay_0.4.0_x64-setup.exe` for 64-bit Windows 10 or 11.

- **Getting started.** Open a video or add a folder directly from the welcome screen. The sample library lets you explore Candyplay before adding your own files. When full subtitles in your preferred language are missing, the player shows you how to choose another track.
- **Player controls.** The player now uses the same icon style as the library. Hover over a control to see its keyboard shortcut. Menus scroll smoothly, and you can find motion smoothing and upscaling together under **Picture and performance**.
- **Skip buttons.** **Skip intro** and **Skip credits** stay in place when the controls hide. They appear even with the controls hidden and fade away after six seconds. The keyboard shortcut still works during the rest of the segment.
- **Intro and credits detection.** Candyplay skips unavailable episodes and no longer gets stuck in an empty mpv window during audio analysis. Reopen a season’s results to review saved timings, analyze remaining episodes or run a fresh scan.
- **Drop-down menus.** The library, season picker, history and settings now follow your theme and accent color. Subtitle settings show a sample of each text and outline color.

### Español

Descarga `Candyplay_0.4.0_x64-setup.exe` para Windows 10 u 11 de 64 bits.

- **Primeros pasos.** Abre un vídeo o añade una carpeta desde la pantalla de bienvenida. Puedes explorar la biblioteca de ejemplo antes de añadir tus archivos. Si faltan subtítulos completos en tu idioma preferido, el reproductor te indica cómo elegir otra pista.
- **Controles del reproductor.** Los iconos siguen el estilo de la biblioteca. Pasa el puntero sobre un control para ver su atajo de teclado. Los menús se desplazan con suavidad y ahora encontrarás la fluidez y el escalado en **Imagen y rendimiento**.
- **Botones de salto.** **Saltar opening** y **Saltar ending** se mantienen a la misma altura aunque se oculte la barra. Aparecen incluso con los controles ocultos y se desvanecen a los seis segundos. El atajo de teclado sigue funcionando hasta que termina el segmento.
- **Detección de openings y endings.** Candyplay omite los episodios que no están disponibles y ya no se queda bloqueado en una ventana vacía de mpv al analizar el audio. Al volver a abrir los resultados de una temporada, puedes revisar los tiempos guardados, analizar los episodios pendientes o repetir la búsqueda.
- **Menús desplegables.** Los selectores de la biblioteca, las temporadas, el historial y los ajustes se adaptan al tema y al color de acento. En los ajustes de subtítulos puedes ver una muestra de cada color de texto y de borde.

[All changes / Todos los cambios](https://github.com/Saicooh/candyplay/compare/v0.3.0...v0.4.0)

## 0.3.0 — 2026-12-28

### English

Download `Candyplay_0.3.0_x64-setup.exe` for 64-bit Windows 10 or 11.

- **MyAnimeList and AniList.** Sign in to either service or both under **Settings → Library → Sync progress**. Finish a new episode to update your lists. Candyplay marks the series as completed when you reach the last known episode.
- **Offline playback.** Each account keeps its own pending updates. Candyplay retries when you reconnect. Select a pending season in Settings to correct its match.
- **Privacy.** Replays, manual changes and playback without history stay out of list updates. Connecting an account leaves your previous watch history on your PC.
- **Discord Rich Presence.** Share your series, episode and progress from **Settings → Playback**. Turn on **Hide activity when paused** to clear your activity until playback resumes. You can also hide a whole session from the player.
- **Player controls.** Move the mouse anywhere over the video to bring up the controls. They stay visible while the pointer rests on the bar. The cursor disappears with the controls, including in the floating window.

### Español

Descarga `Candyplay_0.3.0_x64-setup.exe` para Windows 10 u 11 de 64 bits.

- **MyAnimeList y AniList.** Inicia sesión en una o ambas cuentas desde **Ajustes → Biblioteca → Sincronizar progreso**. Al terminar un episodio nuevo se actualizan tus listas. Si la plataforma conoce el total de episodios, Candyplay marca la serie como completada al terminar el último.
- **Sin conexión.** Cada cuenta conserva sus propios envíos pendientes. Candyplay vuelve a intentarlo cuando recuperas la conexión. Puedes seleccionar una temporada pendiente en Ajustes para corregir su ficha.
- **Privacidad.** Las repeticiones, los cambios manuales y la reproducción sin historial quedan fuera de la sincronización. Al conectar una cuenta, tu historial anterior permanece en tu equipo.
- **Discord Rich Presence.** Comparte la serie, el episodio y el progreso desde **Ajustes → Reproducción**. Activa **Ocultar actividad al pausar** para que desaparezca hasta que reanudes el vídeo. También puedes ocultar toda la sesión desde el reproductor.
- **Controles del reproductor.** Mueve el ratón sobre cualquier parte del vídeo para mostrar los controles. La barra sigue visible mientras el puntero esté sobre ella. El cursor se oculta junto con los controles, también en la ventana flotante.

[All changes / Todos los cambios](https://github.com/Saicooh/candyplay/compare/v0.2.0...v0.3.0)
