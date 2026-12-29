# MyAnimeList, AniList y Discord

[Volver al README](../../README.es.md) &emsp; [English](../en/integrations.md)

## MyAnimeList y AniList

En **Ajustes → Integraciones → Sincronizar progreso**, pulsa **Iniciar sesión con MyAnimeList** o **Iniciar sesión con AniList**. Autoriza a Candyplay en el navegador y vuelve a la aplicación. Puedes conectar ambas cuentas.

Candyplay actualiza las listas que conectes cuando llegas al 80 % de un episodio nuevo, aunque hayas adelantado el vídeo. Si la plataforma conoce el total de episodios, la serie queda como completada al llegar a ese punto del último.

En tu biblioteca, el episodio se marca como visto cuando termina. Si lo cierras antes, puedes continuar donde lo dejaste.

### Elegir qué ver

**Mis listas** se abre en **En curso**. Puedes buscar una serie, elegir una cuenta y cambiar entre lista y cuadrícula. Si las dos cuentas tienen la misma serie, verás el avance de cada una. El botón de reproducción principal continúa desde tu historial local. Si una cuenta va por otro episodio y tienes el archivo, puedes reproducirlo desde su fila.

En **Explorar** y **Calendario**, **En mis listas** busca coincidencias con cualquiera de las cuentas. El filtro se aplica a la página o al día que estás viendo. En el calendario, **En mi PC** comprueba que puedas reproducir ese episodio de esa temporada.

Abre **Sorpréndeme** desde **Biblioteca** o **Mis listas**. Elige series pendientes, en curso o ambas y gira la ruleta. En cada ronda aparecen hasta ocho series con archivos disponibles. Las pendientes necesitan el primer episodio. Puedes volver a girar o reproducir el resultado.

### Editar un anime

Haz clic derecho en una portada de **Mis listas**, **Explorar** o **Calendario**. En **Biblioteca**, abre el menú de la serie y elige **Mis listas**. Usa **+1** para sumar un episodio o escribe el total que has visto. Puedes puntuar con la escala de cada cuenta y desplegar **Más opciones** para editar las fechas, las repeticiones y los comentarios.

Elige **Pendiente**, **En curso**, **En pausa**, **Abandonada**, **Terminada** o **Volviendo a ver**. Pulsa **Guardar** en la fila de la cuenta que quieras actualizar. Si aparece **Fuera de la lista**, guardar un estado añadirá el anime a esa cuenta. Al guardar **Terminada**, todos los episodios quedan como vistos en esa cuenta si la plataforma conoce el total. El cambio manual no modifica tu historial ni la lista local de **Pendientes**.

Si aparece **Sin ficha vinculada** en una temporada, pulsa **Ficha e imágenes** y elige la entrada de AniList que corresponda. Algunas fichas de AniList no tienen equivalente en MyAnimeList.

Para guardar necesitas conexión. Si la entrada cambia mientras editas, pulsa **Reintentar** para leer los datos actuales antes de volver a editar.

### Al terminar una serie

Si la sincronización completa una serie sin nota, al volver del reproductor puedes **Puntuar** u omitir el aviso. **Qué ver después** abre la ficha con las secuelas y recomendaciones disponibles en AniList. Si te interesa una serie que aún no tienes, puedes guardarla en **Pendientes**.

En **Mis listas → Estadísticas**, el tiempo local se mide desde esta actualización y excluye las pausas, las esperas de red y la reproducción sin historial. Cada cuenta muestra por separado una estimación basada en la duración conocida y los episodios vistos.

### Qué se sincroniza automáticamente

Si te saltas el episodio 6 y ves el 7, la lista mostrará 7 episodios vistos. Si ya ibas por el 8, conservarás ese avance.

Candyplay consulta tus listas al abrirlas o filtrar por ellas y las mantiene en memoria. Tu historial anterior se queda en el equipo. Volver a ver un episodio o marcarlo manualmente como visto en la biblioteca no cambia tus listas.

Si ves un episodio sin conexión, Candyplay vuelve a intentarlo cuando recuperas la conexión. Cada cuenta tiene sus propios envíos pendientes.

### Si una temporada no se actualiza

En **Ajustes → Integraciones**, selecciona la temporada pendiente y elige la ficha de AniList que corresponda. Comprueba que la numeración de los episodios coincida con la de la plataforma.

Candyplay omite los especiales de la temporada 0, los vídeos sin identificar y las temporadas con **Solo archivos locales**.

Si caduca el permiso de una cuenta, pulsa **Renovar permiso** en **Ajustes → Integraciones** y autoriza de nuevo la misma cuenta para conservar los envíos pendientes.

### Desconectar una cuenta

**Desconectar** borra el permiso guardado en tu equipo y descarta los envíos pendientes de esa cuenta. Los cambios que ya aparecen en la lista se conservan. Para retirar el permiso también en AniList o MyAnimeList, quita Candyplay en los ajustes de esa cuenta.

## Discord Rich Presence

Por defecto, Candyplay no comparte lo que ves. Si quieres mostrarlo en tu perfil, permite compartir tu actividad en Discord de escritorio. En Candyplay, activa **Ajustes → Integraciones → Mostrar lo que veo en Discord** y guarda los cambios.

Debajo del nombre de la serie verás `S2E5: Nombre del episodio`. Si activas **Ocultar spoilers** o falta el título, solo aparecerá `S2E5`. Los vídeos sin ficha en AniList o TMDB aparecen como "Watching a video".

Para ocultar tu actividad en algunos momentos:

- Activa **Ocultar actividad al pausar** en **Ajustes → Integraciones** para que la serie desaparezca mientras el vídeo está en pausa. Volverá a mostrarse al reanudarlo.
- Desmarca **Más opciones → Mostrar en Discord** en el reproductor para ocultarla hasta que vuelvas a la biblioteca. Candyplay seguirá guardando tu progreso.

Los episodios que ves con **Reproducir sin historial** nunca aparecen en Discord.
