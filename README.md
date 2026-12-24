<h1 align="center">Candyplay</h1>
<p align="center">Organiza y reproduce tu colección de anime en Windows.</p>

![Biblioteca de ejemplo de Candyplay con el episodio actual y las series en curso](.github/assets/candyplay.png)

- Agrupa tus vídeos por serie y temporada sin moverlos ni renombrarlos.
- Retoma cada episodio donde lo dejaste, incluso si cambias de versión.
- Detecta y salta las introducciones y los créditos que se repiten entre episodios.
- Busca frases en los subtítulos sin ver diálogos de escenas futuras.

## Primeros pasos en Windows x64

Para compilar Candyplay necesitas Node.js con npm y [las herramientas de Tauri para Windows](https://v2.tauri.app/start/prerequisites/). Abre PowerShell en la raíz del proyecto y ejecuta estos comandos.

```powershell
npm.cmd ci
npm.cmd run release
```

La primera compilación descarga [mpv](https://mpv.io/) y las [imágenes de ejemplo](scripts/art.json). Requiere `curl` y una versión de `tar` compatible con 7z.

Abre `build\Candyplay\Candyplay.exe` y arrastra un vídeo a la ventana. Para importar una serie completa, elige **Añadir carpeta**.

## Fichas y privacidad

Tus vídeos y tu historial se quedan en tu equipo. Para buscar portadas y sinopsis, Candyplay envía los títulos de las series a AniList y, si lo configuras, a TMDB.

En **Ajustes → Biblioteca** puedes desactivar la búsqueda automática o añadir tu [token de lectura de TMDB](https://developer.themoviedb.org/docs/authentication-application).

<details>
<summary>Desarrollo y pruebas</summary>

Usa `npm.cmd run desktop` para abrir la aplicación en modo de desarrollo.

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

</details>

---

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
