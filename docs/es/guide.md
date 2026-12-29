# Usar Candyplay

[Volver al README](../../README.es.md) · [English](../en/guide.md)

La primera vez que abras Candyplay con la biblioteca vacía, un tutorial te mostrará cómo añadir una carpeta, continuar un episodio y guardar un anime para después. Puedes repetirlo en **Ajustes → Acerca de → Ver tutorial**.

## Tu biblioteca

En **Inicio**, el banner permite retomar una serie y **Seguir viendo** reúne las demás. Pulsa la miniatura para reproducir o el título para ver los episodios. Si quedan 30 segundos o menos y tienes el siguiente episodio, puedes saltar a él desde el banner.

En **Biblioteca** puedes filtrar las series por estado. Abre una para ver tu progreso por temporada. Si tienes varias versiones del mismo episodio, puedes cambiar de una a otra sin perder el progreso.

Para usar tus propias imágenes, guarda `poster.jpg`, `banner.jpg` o `logo.png` en la carpeta de los vídeos. Candyplay las mostrará en lugar de las descargadas.

En **Historial** puedes consultar lo que viste y guardar o restaurar una copia de tu progreso.

### Fichas

Candyplay obtiene las portadas y las sinopsis de AniList. Si también quieres usar TMDB, añade tu [token de lectura](https://developer.themoviedb.org/docs/authentication-application) en **Ajustes → Biblioteca**.

Si desactivas **Buscar fichas automáticamente** en esa misma sección, Inicio también dejará de mostrar las novedades.

## Explorar y Calendario

**Explorar** busca por título en AniList y permite ver el anime por temporada, género o ranking. Abre una ficha para ver tus episodios o pulsa **Añadir carpeta** si Candyplay no ha encontrado ninguno. **Pendientes** guarda el anime en una lista local, independiente de las cuentas conectadas.

En **Ranking** puedes cambiar entre AniList y MyAnimeList sin iniciar sesión. Cada fuente tiene sus propios puestos y notas. AniList permite filtrar por género y MyAnimeList por formato (series de TV, películas, OVA o especiales).

**Calendario** muestra las emisiones de AniList en tu zona horaria, por semana o por mes. Son fechas de emisión, así que es posible que todavía no tengas el archivo de un episodio que aparezca ahí.

Candyplay consulta el ranking de MyAnimeList sin usar tu cuenta. Al abrir una ficha, busca en AniList el identificador de MyAnimeList para añadir el tráiler y los personajes cuando estén disponibles.

## Reproductor

Pulsa `S` para elegir el audio y los subtítulos. Con **Recordar para esta serie**, Candyplay conserva tu elección para los siguientes episodios.

Para cambiar la velocidad, abre **Más opciones → Velocidad** y arrastra el deslizador entre 0,5× y 2×. Los botones **−** y **+** y la rueda del ratón avanzan en pasos de 0,05×. Para ajustar de 0,01× en 0,01×, pulsa `Tab` al abrir el panel y usa las flechas. Puedes guardar la velocidad inicial en **Ajustes → Reproducción**.

### Atajos

| Tecla    | Acción                                                                 |
| -------- | ---------------------------------------------------------------------- |
| `Ctrl+K` | Buscar en tu biblioteca                                                |
| `S`      | Elegir el audio y los subtítulos                                       |
| `O`      | Saltar la introducción o los créditos cuando Candyplay los detecte     |
| `N`      | Pasar al siguiente episodio                                            |
| `L`      | Abrir la lista de episodios y la cola de reproducción                  |
| `A`      | Repetir la última frase subtitulada                                    |
| `P`      | Buscar una frase en los subtítulos sin ver diálogos de escenas futuras |
| `C`      | Guardar el fotograma actual                                            |
| `W`      | Cambiar a una ventana flotante                                         |
| `F1`     | Ver todos los atajos del reproductor                                   |

Puedes cambiarlos en **Ajustes → Atajos**. Las teclas para comparar los modos de imagen están en [Modo Fluido y escalado](picture.md).

## Verificar el instalador

A partir de la versión 0.6.0 puedes comprobar con [GitHub CLI](https://cli.github.com/) que GitHub compiló el instalador a partir de este repositorio:

```powershell
gh attestation verify <instalador> --repo Saicooh/candyplay
```
