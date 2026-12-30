# MyAnimeList, AniList y Discord

[Volver al README](../../README.es.md) &emsp; [English](../en/integrations.md)

## MyAnimeList y AniList

En **Ajustes → Integraciones → Sincronizar progreso**, pulsa **Iniciar sesión con MyAnimeList** o **Iniciar sesión con AniList**. Autoriza a Candyplay en el navegador y vuelve a la aplicación. Puedes conectar ambas cuentas.

Por defecto, Candyplay actualiza las listas cuando llegas al 80 % de un episodio nuevo, aunque hayas adelantado el vídeo. En **Porcentaje del vídeo** puedes elegir entre el 10 % y el 100 %. Pulsa **Guardar** para aplicar el ajuste a las próximas reproducciones. Los envíos pendientes conservan el porcentaje que elegiste al ver el episodio.

En tu biblioteca, el episodio se marca como visto cuando termina. Si lo cierras antes, puedes continuar donde lo dejaste.

### Comparar la biblioteca y las listas

Con una o ambas cuentas conectadas, abre **Ajustes → Integraciones → Sincronizar listas**. Candyplay compara los identificadores de cada temporada con las listas. El avance local cuenta los episodios vistos consecutivos desde el primero. Si omites el 2 y ves el 1 y el 3, el contador llega al 3. El 2 sigue sin verse en Candyplay y queda fuera de la importación mientras esté omitido. Si la numeración no coincide, abre el menú de la serie en **Biblioteca** y pulsa **Detectar temporadas** antes de comparar.

Verás un resumen de lo que cambiará en Candyplay, MyAnimeList y AniList con el avance más alto de cada serie. Desmarca un sitio para no tocarlo y pulsa **Actualizar**. Para decidir serie por serie, abre **Revisar las series una por una**: en **Usar el avance de** puedes elegir otro origen. Si es menor, la serie se desmarca y se avisa de que bajará el avance de una cuenta. Las series que solo añadirían archivos sin ver a una lista, o que solo difieren en el estado, aparecen ahí sin marcar. Las notas, comentarios, fechas y repeticiones se conservan. En Candyplay solo se marcan episodios sin empezar.

Para revisar lo que envía el reproductor, activa **Confirmar antes de enviar** y guarda los cambios. En **Integraciones** podrás enviar o descartar el último avance de cada temporada por cuenta. El descarte no afecta al historial local.

Si solo una cuenta marca una serie como **Volviendo a ver**, Candyplay omite la serie aunque la hayas terminado en la biblioteca. Si ambas indican una repetición, puedes comparar sus avances entre sí. El historial local queda fuera de esa comparación.

Si una serie no tiene una equivalencia segura, el número de episodios es incompatible o la entrada de destino cambió desde la comparación, Candyplay la omite. Si detienes la sincronización, los cambios ya guardados se conservan.

### Elegir qué ver

**Mis listas** se abre en **En curso**. Puedes buscar una serie, elegir una cuenta y cambiar entre lista y cuadrícula. Si las dos cuentas tienen la misma serie, verás el avance de cada una. El botón de reproducción principal continúa desde tu historial local. Si una cuenta va por otro episodio y tienes el archivo, puedes reproducirlo desde su fila.

En **Explorar** y **Calendario**, **En mis listas** busca coincidencias con cualquiera de las cuentas. El filtro se aplica a la página o al día que estás viendo. En el calendario, **En mi PC** comprueba que puedas reproducir ese episodio de esa temporada.

Abre **Sorpréndeme** desde **Biblioteca** o **Mis listas**. Elige series pendientes, en curso o ambas y gira la ruleta. En cada ronda aparecen hasta ocho series con archivos disponibles. Las pendientes necesitan el primer episodio. Puedes volver a girar o reproducir el resultado.

### Editar un anime

Haz clic derecho en una portada de **Mis listas**, **Explorar** o **Calendario**. En **Biblioteca**, abre el menú de la serie y elige **Mis listas**. Usa **+1** para sumar un episodio o escribe el total que has visto. Puedes puntuar con la escala de cada cuenta y desplegar **Más opciones** para editar las fechas, las repeticiones y los comentarios.

Elige **Pendiente**, **En curso**, **En pausa**, **Abandonada**, **Terminada** o **Volviendo a ver**. Pulsa **Guardar** en la fila de la cuenta que quieras actualizar. Si aparece **Fuera de la lista**, guardar un estado añadirá el anime a esa cuenta. Al guardar **Terminada**, todos los episodios quedan como vistos en esa cuenta si la plataforma conoce el total. El cambio manual no modifica tu historial ni la lista local de **Pendientes**.

Si aparece **Sin ficha vinculada** en una temporada, pulsa **Ficha e imágenes** y elige la entrada de AniList que corresponda. Algunas fichas de AniList no tienen equivalente en MyAnimeList.

En **Episodios vistos** puedes subir o bajar la cuenta. Si bajas el número de episodios de una serie terminada con un total conocido, el estado cambia a **En curso**. Puedes elegir otro antes de guardar.

**Tu nota** usa la escala de cada cuenta. Para quitar la puntuación, elige **Sin nota** o borra el número.

Para guardar necesitas conexión. Si la ficha cambia mientras editas, pulsa **Reintentar** para leer los datos actuales antes de volver a editar.

### Historial de sincronización

Abre **Ajustes → Integraciones → Historial de sincronización** para consultar los últimos 20 cambios por cuenta y las últimas 20 importaciones a Candyplay. Incluye los envíos del reproductor y los cambios que aplicaste al comparar listas. Se guardan en memoria hasta cerrar Candyplay. Desconectar una cuenta borra su historial de envíos.

Pulsa **Deshacer** y confirma el destino. Si hay varios envíos de una serie a la misma cuenta, empieza por el más reciente. Candyplay comprueba que el avance y la ficha siguen como estaban. Deshacer una importación deja pendientes los episodios que se marcaron al importar. Si ya cambió alguno, se conserva toda la importación.

### Deshacer un envío automático

Pulsa **Deshacer** en el aviso de sincronización o en **Mis listas**. En **Ajustes → Integraciones** también puedes revisar el último envío de cada cuenta. Confirma en la cuenta que quieras corregir. Si la serie ya estaba en tu lista, Candyplay recupera el estado y el progreso anteriores y quita las fechas que añadió en ese envío. Si Candyplay acaba de añadirla, verás **Quitar de la lista**. El historial local se conserva.

### Al terminar una serie

Si la sincronización completa una serie sin nota, al volver del reproductor puedes **Puntuar** u omitir el aviso. **Qué ver después** abre la ficha con las secuelas y recomendaciones disponibles en AniList. Si te interesa una serie que aún no tienes, puedes guardarla en **Pendientes**.

En **Mis listas → Estadísticas**, el tiempo local se mide desde esta actualización y excluye las pausas, las esperas de red y la reproducción sin historial. Cada cuenta muestra por separado una estimación basada en la duración conocida y los episodios vistos.

### Qué se sincroniza automáticamente

Al alcanzar el porcentaje elegido en el episodio 1 de una serie sin progreso previo, Candyplay registra la fecha de inicio. Si la plataforma conoce el total de episodios, registra la fecha de término al llegar a ese porcentaje en el último. En un anime de un solo episodio guarda ambas fechas. Respeta las fechas que ya tengas en cada cuenta y omite las repeticiones.

Si te saltas el episodio 6 y ves el 7, la lista mostrará 7 episodios vistos. Si ya ibas por el 8, conservarás ese avance.

Candyplay consulta tus listas al abrirlas o filtrar por ellas y las mantiene en memoria. Tu historial anterior se queda en el equipo. Volver a ver un episodio o marcarlo manualmente como visto en la biblioteca no cambia tus listas.

Si ves un episodio sin conexión, Candyplay lo sincroniza cuando recuperas la conexión y conserva la fecha local en que lo viste. Cada cuenta tiene sus propios envíos pendientes.

### Si una temporada no se actualiza

En **Ajustes → Integraciones**, selecciona la temporada pendiente y elige la ficha de AniList que corresponda. Comprueba que la numeración de los episodios coincida con la de la plataforma.

Candyplay omite los especiales de la temporada 0, los vídeos sin identificar y las temporadas con **Solo archivos locales**.

Si caduca el permiso de una cuenta, pulsa **Renovar permiso** en **Ajustes → Integraciones** y autoriza de nuevo la misma cuenta para conservar los envíos pendientes.

### Desconectar una cuenta

**Desconectar** borra el permiso guardado en tu equipo y descarta los envíos pendientes de esa cuenta. Los cambios que ya aparecen en la lista se conservan. Para retirar el permiso también en AniList o MyAnimeList, quita Candyplay en los ajustes de esa cuenta.

## Discord Rich Presence

Por defecto, Candyplay no comparte lo que ves. Si quieres mostrarlo en tu perfil, permite compartir tu actividad en Discord de escritorio. En Candyplay, activa **Ajustes → Integraciones → Mostrar lo que veo en Discord** y guarda los cambios.

Debajo del nombre de la serie verás `S2E5: Nombre del episodio`. Si activas **Ocultar spoilers** o falta el título, solo aparecerá `S2E5`. Los vídeos sin ficha en AniList o TMDB aparecen como "Watching a video".

En una sala verás `S2E5 · In a room` y el número de personas. El nombre del episodio pasa al texto de la imagen.

En **Enlace del anime**, elige **AniList** (predeterminado) o **MyAnimeList**. Discord muestra un solo botón para el anime. Si Candyplay no encuentra la ficha elegida, oculta el enlace. Las invitaciones a salas tienen prioridad. La vista previa de Candyplay atenúa la imagen en pausa. En Discord cambia el icono de reproducción a pausa.

Activa **Mostrar una miniatura del episodio** para cambiar la portada por una imagen del episodio. Candyplay busca el título de la serie en TVMaze. Si no hay imagen, mantiene la portada. Solo si activas **Subir un fotograma si no hay imagen**, Candyplay enviará un fotograma del vídeo a un servicio público (x0.at, Litterbox, freeimage.host, imglink.cc o tempfile.org). Cualquiera que tenga el enlace podrá verlo. Esta opción viene desactivada. Si Discord no puede mostrar la miniatura, vuelve la portada. Las películas siempre usan su portada.

Con **Ocultar spoilers**, la miniatura de un episodio nuevo aparece cuando ya has visto una quinta parte.

Para ocultar tu actividad en algunos momentos:

- Activa **Ocultar actividad al pausar** en **Ajustes → Integraciones** para que la serie desaparezca mientras el vídeo está en pausa. Volverá a mostrarse al reanudarlo.
- Desmarca **Más opciones → Mostrar en Discord** en el reproductor para ocultarla hasta que vuelvas a la biblioteca. Candyplay seguirá guardando tu progreso.

### Invitar a una sala

1. Abre Discord de escritorio. En **Ajustes → Integraciones → Discord** de Candyplay, activa **Mostrar lo que veo en Discord** y **Permitir que entren a mis salas desde Discord**. Pulsa **Guardar cambios**.
2. En **Ver en grupo**, crea una sala. Elige **Con mi permiso** si quieres aceptar a cada persona. Discord recibe la invitación y también pueden usarla quienes vean tu actividad.
3. Abre un chat de Discord y pulsa **+ → Invitar a jugar a Candyplay**. Puedes hacerlo antes de elegir un episodio o durante la reproducción. Mientras se admiten invitaciones, Discord muestra Candyplay como un juego.
4. Al pulsar **Unirse** en Discord, Candyplay se abre en el PC de la otra persona. Si ya está viendo un vídeo, la invitación espera a que lo cierre. Cada persona necesita su propia copia del episodio.

Si falta la opción, pulsa **Probar conexión** en Candyplay. Comprueba que compartes tu actividad en Discord, que quedan plazas y que la sala admite gente. Si usas otro cliente, una versión anterior de Candyplay o un servidor con una dirección muy larga, también puedes usar **Copiar código** en la sala.

Los episodios que ves con **Reproducir sin historial** nunca aparecen en Discord.
