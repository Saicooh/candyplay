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

## Cambiar la base de datos

Aumenta `SCHEMA` en `src-tauri/src/catalog/store.rs` solo si una versión anterior podría dañar o leer mal la biblioteca, porque dejará de abrirla. Añadir una tabla o una columna opcional no lo requiere.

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

**Ver en grupo** necesita un [servidor](../../server/README.es.md). Guarda su dirección, sin `https://`, como secreto `CANDYPLAY_ROOMS` de GitHub Actions. En local usa la variable de entorno del mismo nombre. Si una compilación no la tiene, cada persona puede escribir la dirección en **Ajustes → Integraciones** o entrar con un enlace.

Los códigos escritos a mano van siempre a esa dirección. Si la cambias, los de las versiones anteriores dejan de servir para las nuevas.

### Clave de firma

Guarda la clave que firma las actualizaciones como `TAURI_SIGNING_PRIVATE_KEY` en un entorno `release` que solo acepte etiquetas `v*` y requiera tu aprobación. No dejes una copia en los secretos del repositorio.

### Versión y etiqueta

Actualiza la versión en npm y Cargo, añade las novedades a [CHANGELOG.md](../../CHANGELOG.md) y sube la etiqueta correspondiente, por ejemplo `v0.3.0`. GitHub compila y publica el instalador.

Antes de etiquetar **cada versión**, incluidas las de corrección, prepara la ventana de **Novedades**. En `src/lib/news.ts`, iguala `edition` al número de versión y actualiza `highlights`. Revisa los textos de `news` en `locales/es.json` y `locales/en.json`, los iconos y accesos directos en `src/dialogs/News.svelte` y las vistas previas en `src/dialogs/NewsPreview.svelte`. Comprueba que la ventana aparece una sola vez al actualizar y que puedes volver a abrirla desde **Ajustes → Acerca de → Ver novedades**.
