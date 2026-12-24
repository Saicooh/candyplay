<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>

![Biblioteca de ejemplo de Candyplay con el episodio actual y las series en curso](.github/assets/candyplay.png)

- Agrupa tus vídeos por serie y temporada sin moverlos ni renombrarlos.
- Retoma cada episodio donde lo dejaste, incluso si cambias de versión.
- Detecta y salta las introducciones y los créditos que se repiten entre episodios.
- Busca una frase en los subtítulos sin que te salgan diálogos de escenas futuras.
- Suaviza el movimiento con [Lossless Scaling](https://store.steampowered.com/app/993090/) si lo tienes instalado.

## Primeros pasos en Windows x64

Para compilar Candyplay necesitas Node.js con npm y [las herramientas de Tauri para Windows](https://v2.tauri.app/start/prerequisites/). Después, abre PowerShell en la raíz del proyecto y ejecuta:

```powershell
npm.cmd ci
npm.cmd run release
```

La primera vez se descargan también [mpv](https://mpv.io/) y las [imágenes de ejemplo](scripts/art.json), así que necesitas `curl` y una versión de `tar` compatible con 7z.

También se compila un segundo mpv para usar Lossless Scaling. Tarda unos minutos, ocupa unos 3 GB en `.tools` y no funciona si la ruta del proyecto tiene espacios o acentos. Si falla, Candyplay se compila igual y el modo Fluido usa la interpolación de mpv.

Cuando termine, abre `build\Candyplay\Candyplay.exe` y arrastra un vídeo a la ventana. Si quieres importar una serie completa, elige **Añadir carpeta**.

## Modo Fluido

El modo Fluido crea imágenes intermedias entre los fotogramas del vídeo. Se activa en **Ajustes → Reproducción → Modo de imagen** o con la tecla `I` durante el vídeo.

Si tienes Lossless Scaling en Steam, Candyplay lo encuentra solo y genera con él una imagen para cada refresco de la pantalla. No hace falta abrirlo ni configurarlo. Sin él, con vídeos HDR o si la tarjeta gráfica no llega, se usa la interpolación de mpv.

Candyplay lee los archivos de Lossless Scaling donde están instalados y no los copia. Puedes dejar de usarlo en **Ajustes → Reproducción → Escalado y fluidez**.

## Fichas y privacidad

Tus vídeos y tu historial se quedan en tu equipo. Lo que sí envía Candyplay son los títulos de las series, para buscar portadas y sinopsis en AniList y, si lo configuras, en TMDB.

En **Ajustes → Biblioteca** puedes desactivar la búsqueda automática o añadir tu [token de lectura de TMDB](https://developer.themoviedb.org/docs/authentication-application).

<details>
<summary>Desarrollo y pruebas</summary>

Para abrir la aplicación en modo de desarrollo, usa `npm.cmd run desktop`. Las comprobaciones y las pruebas se ejecutan así:

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

</details>

---

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
