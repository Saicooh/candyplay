# MyAnimeList, AniList y Discord

[Volver al README](../../README.es.md) &emsp; [English](../en/integrations.md)

## MyAnimeList y AniList

En **Ajustes → Integraciones → Sincronizar progreso**, pulsa **Iniciar sesión con MyAnimeList** o **Iniciar sesión con AniList**. Autoriza a Candyplay en el navegador y vuelve a la aplicación. Puedes conectar ambas cuentas.

Por defecto, Candyplay actualiza las listas cuando llegas al 80 % de un episodio nuevo, aunque hayas adelantado el vídeo. En **Porcentaje del vídeo** puedes elegir entre el 10 % y el 100 %. Pulsa **Guardar** para aplicar el ajuste a las próximas reproducciones. Los envíos pendientes conservan el porcentaje que elegiste al ver el episodio.

En tu biblioteca, el episodio se marca como visto cuando termina. Si lo cierras antes, puedes continuar donde lo dejaste.

### Cambiar el estado, el progreso y la nota

Abre la ficha del anime en **Explorar** o **Calendario**, o elige una temporada en **Biblioteca**. Pulsa **Mis listas** para consultar el estado y los episodios vistos en cada cuenta conectada.

Elige **Pendiente**, **En curso**, **En pausa**, **Abandonada**, **Terminada** o **Volviendo a ver**. Pulsa **Guardar** en la fila de la cuenta que quieras actualizar. Si aparece **Fuera de la lista**, guardar un estado añadirá el anime a esa cuenta. Al guardar **Terminada**, todos los episodios quedan como vistos en esa cuenta si la plataforma conoce el total. El cambio manual no modifica tu historial ni la lista local de **Pendientes**.

Si aparece **Sin ficha vinculada** en una temporada, pulsa **Ficha e imágenes** y elige la entrada de AniList que corresponda. Algunas fichas de AniList no tienen equivalente en MyAnimeList.

En **Episodios vistos** puedes subir o bajar la cuenta. Si bajas el número de episodios de una serie terminada con un total conocido, el estado cambia a **En curso**. Puedes elegir otro antes de guardar.

**Tu nota** usa la escala de cada cuenta. Para quitar la puntuación, elige **Sin nota** o borra el número. Si el último episodio completa la serie en tu lista y aún no tiene nota, pulsa **Puntuar** en el aviso que aparece al volver a Candyplay.

Para guardar necesitas conexión. Si la ficha cambia mientras editas, pulsa **Reintentar** para leer los datos actuales antes de volver a editar.

### Deshacer un envío automático

Pulsa **Deshacer** en el aviso de sincronización o en **Mis listas**. En **Ajustes → Integraciones** también puedes revisar el último envío de cada cuenta. Confirma en la cuenta que quieras corregir. Si la serie ya estaba en tu lista, se recuperan el estado y el progreso anteriores. Si Candyplay acaba de añadirla, verás **Quitar de la lista**. El historial local se conserva.

Mientras Candyplay está abierto, recuerda el último envío automático de hasta 20 animes por cuenta. La opción deja de estar disponible si cambias la ficha, desconectas la cuenta o cierras la aplicación.

### Qué se sincroniza automáticamente

Si te saltas el episodio 6 y ves el 7, la lista mostrará 7 episodios vistos. Si ya ibas por el 8, conservarás ese avance.

Candyplay no importa tu lista ni sube tu historial anterior. Las repeticiones y los episodios que marcas manualmente como vistos no cuentan.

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
