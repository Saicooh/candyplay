# Compilar, probar y traducir Candyplay

[Volver al README](../../README.es.md) &emsp; [English](../en/development.md)

## Compilar

Necesitas Node.js con npm y las [herramientas de Tauri para Windows](https://v2.tauri.app/start/prerequisites/). Ejecuta estos comandos en PowerShell desde la carpeta del proyecto.

```powershell
npm.cmd ci
npm.cmd run release
```

La aplicación queda en `build\Candyplay` y el instalador en `build`.

Se descarga el [mpv](https://mpv.io/) indicado en `scripts/mpv.json`, que GitHub compila con [este script](../../scripts/mpv/build.sh). Si falta ese archivo o cambias `scripts/mpv`, mpv se compila en tu equipo y ocupa unos 3 GB en `.tools`. Evita espacios y acentos en la ruta del proyecto. Si la compilación local falla, se descarga una versión de mpv sin soporte para Lossless Scaling.

Abre Candyplay en modo de desarrollo con `npm.cmd run desktop`.

## Probar

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

### Salas en local

Con Node.js 24 o posterior, ejecuta `npm.cmd --prefix server ci`, `npm.cmd --prefix server run check` y `npm.cmd --prefix server test`. Para probar dos reproductores, inicia el servidor con `npm.cmd --prefix server start`. Desde otra ventana de PowerShell, con mpv disponible y un vídeo local de al menos 30 segundos, ejecuta

```powershell
$env:CANDYPLAY_TEST_PORT = '8787'
$env:CANDYPLAY_TEST_VIDEO = (Resolve-Path '.\prueba.mkv').Path
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored two_players_share_chat
```

La prueba crea una sala local, entra por invitación, reproduce dos copias, salta desde la segunda, envía un mensaje y comprueba la pausa compartida. No utiliza la biblioteca personal.

## Cambiar la base de datos

Aumenta `SCHEMA` en `src-tauri/src/catalog/store.rs` solo si una versión anterior podría dañar o leer mal la biblioteca, porque dejará de abrirla. Añadir una tabla o una columna opcional no lo requiere.

El esquema 2 separa el archivo (`media.id`), el episodio (`episode_id`) y la serie (`series_id`). Las ediciones de un episodio comparten identificador. Los especiales NCOP, NCED, OVA y OAD se distinguen aunque compartan número. Las versiones anteriores podían aplicar una marca de visto a todos ellos. Conserva la copia de SQLite anterior a la migración si necesitas volver a una versión antigua.

La migración se ejecuta en una transacción. Al cambiar la numeración de varias ediciones, usa `stage_numbers` y `finish_numbers` dentro de la misma transacción. Las copias JSON se pueden llevar a otra biblioteca, por lo que usan nombres y numeración en lugar de identificadores locales.

Cada ventana envía su última revisión con `since`. SQLite registra los cambios en la misma transacción que la edición. `snapshot_since` devuelve los archivos modificados, los identificadores eliminados y, si cambiaron, las preferencias de la biblioteca. Al superar 4.096 cambios pendientes devuelve una copia completa.

## Reproducción

`src/lib/playbackPlan.ts` elige la edición y los destinos de navegación. Rust inicia mpv con un canal privado de IPC, guarda el progreso y gestiona las listas. Lua dibuja los controles, modifica la cola durante el vídeo y envía los eventos. Rust lee `status.json` al terminar para recuperar el último estado si mpv cerró antes el canal.

Las sesiones públicas emiten `playback-state`. El comando `control_playback` admite `pause`, `seek` en segundos y `speed` entre 0,5 y 2. Requiere el token de la sesión activa. El modo privado omite estos eventos y el registro de progreso.

## Traducir

Traduce una copia de [`locales/en.json`](../../locales/en.json) y guárdala con el código del idioma, por ejemplo `locales/fr.json`. `npm.cmd test` te avisa si falta algún texto.

## Publicar una versión

### Clientes para iniciar sesión

Para incluir el inicio de sesión, registra cada cliente una vez y configura su identificador público como secreto de GitHub Actions. El ranking de MyAnimeList también usa `CANDYPLAY_MAL_CLIENT_ID`.

| Cliente | Dirección de retorno | Secreto de GitHub Actions |
| --- | --- | --- |
| MyAnimeList (tipo `other`) | `http://127.0.0.1:52841/callback` | `CANDYPLAY_MAL_CLIENT_ID` |
| [AniList](https://anilist.co/settings/developer) | `http://127.0.0.1:52842/callback` | `CANDYPLAY_ANILIST_CLIENT_ID` |

En local, usa las variables de entorno del mismo nombre o la sección `[env]` de `.cargo/config.toml`. Nunca incluyas el Client Secret ni tokens personales en la compilación.

### Servidor de salas

**Ver en grupo** necesita un [servidor](../../server/README.es.md). Para incluir un servidor predeterminado, guarda su dirección, sin `https://`, como secreto `CANDYPLAY_ROOMS` de GitHub Actions. En local usa la variable de entorno del mismo nombre. Si una compilación no la tiene, cada persona puede escribir la dirección en **Ajustes → Integraciones** o entrar con un código que la incluya.

**Copiar código** añade `@` y la dirección cuando la sala no está en el servidor predeterminado. Un código sin dirección usa el servidor seleccionado. Las invitaciones de Discord llevan un enlace con la dirección.

### Clave de firma

Guarda la clave que firma las actualizaciones como `TAURI_SIGNING_PRIVATE_KEY` en un entorno `release` que solo acepte etiquetas `v*` y requiera tu aprobación. No dejes una copia en los secretos del repositorio.

### Versión y etiqueta

Actualiza la versión en npm y Cargo, añade las novedades a [CHANGELOG.md](../../CHANGELOG.md) y sube la etiqueta correspondiente, por ejemplo `v0.3.0`. GitHub compila y publica el instalador.

Antes de etiquetar **cada versión**, incluidas las de corrección, prepara la ventana de **Novedades**. En `src/lib/news.ts`, añade al principio de `releases` una entrada con `version` y `highlights`. Destaca solo lo que sea importante para quien usa Candyplay, sin un número fijo de funciones. Los ajustes, las correcciones y las mejoras menores van solo en `CHANGELOG.md`. Usa claves nuevas y conserva las anteriores para quienes se salten versiones. Revisa los textos de `news` en `locales/es.json` y `locales/en.json`, los iconos y accesos directos en `src/dialogs/News.svelte` y las vistas previas en `src/dialogs/NewsPreview.svelte`.

Prueba una actualización desde la versión anterior y otra desde una más antigua. Comprueba que el aviso automático aparece una sola vez y agrupa solo las versiones pendientes. En **Ajustes → Acerca de → Ver novedades** deben aparecer todos los destacados. **Todas las notas** usa las viñetas de cada versión bajo los encabezados `### English` y `### Español` de `CHANGELOG.md`.
