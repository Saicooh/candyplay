<h1 align="center">Candyplay</h1>
<p align="center">Organize and play your anime collection on Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Download for Windows</b></a> &emsp; <a href="docs/en/guide.md">Guide</a> &emsp; <a href="README.es.md">Español</a></p>

Candyplay groups the videos on your PC by series and season without moving or renaming them. It finds covers and synopses, remembers where you stopped and comes with its own player, built on [mpv](https://mpv.io/).

![Candyplay home screen with a Frieren episode ready to continue, other series in progress and today's broadcasts](.github/assets/candyplay.en.webp)

## Features

### Library

- Your videos are grouped by series and season. Different versions of an episode share the same progress.
- Pick up any series where you left off, or press `Ctrl+K` to search by title, file name or folder.
- Add folders from your PC or your network. If one goes offline, Candyplay keeps your progress.
- If a series is misidentified, you can change its match, fix the numbering or merge it with another. Your files stay as they are.
- Back up your history and restore it when you need it.

### Player

- Skip intros and credits. Candyplay uses the video's chapters or, if you ask it to, compares the audio of several episodes to find them. You can also mark them yourself.
- Search the subtitles up to the scene you've reached, or replay the last line.
- Keep your audio and subtitle choices for each series. You can also load subtitle files and adjust their timing.
- Queue episodes, watch in a floating window, change the speed from 0.5× to 2× and save frames as images.
- **Hide spoilers** covers titles and images for episodes after the last one you started. **Play without history** doesn't save your progress or share the episode.
- Filter filler and recaps, edit episode labels and see how many main episodes are left. **Home** alerts continue into the next season.

### Watch together

- Create a room and send its code to the others.
- Everyone opens their own file. Pauses, seeks and episode changes reach everyone.
- Chat and react without leaving the video.

### Discover and track

- Browse anime by season, genre or ranking, read the synopsis and open the trailer. You don't need an account.
- See what airs each day in your time zone, and save anime for later in **Plan to watch**.
- Connect MyAnimeList or AniList and choose when your lists update. Open **Settings → Integrations** to compare progress with your library, import watched episodes and undo changes from this session. You can also show what you're watching on Discord.
- Open **Surprise me** and spin the wheel to choose a series you can play from your library right now.

### Make it yours

- Choose a light or dark theme, an accent color and one of four player styles.
- Pick the buttons you want in the player, change the shortcuts and style the subtitles.

### Picture

- Smooth out motion with mpv or [Lossless Scaling](https://store.steampowered.com/app/993090/).
- Sharpen low-resolution videos with [ArtCNN](https://github.com/Artoriuz/ArtCNN), [Anime4K](https://github.com/bloc97/Anime4K), FSR 1, NVIDIA Image Scaling or SGSR.
- Not sure what your PC can handle? Candyplay can test it in about 30 seconds and recommend settings.

![Saiki’s hair and the rims of his glasses look sharper with Anime4K on the right.](.github/assets/comparison.webp)

<p align="center"><sub>From 720p to 4K. Normal upscaling on the left, Anime4K on the right. <a href="docs/en/picture.md">See more comparisons</a>.</sub></p>

## Install

You'll need 64-bit Windows 10 or 11.

1. Download the file ending in `-setup.exe` from the [latest release](https://github.com/Saicooh/candyplay/releases/latest) and open it.
2. If Windows doesn't recognize the app, check that the installer came from that page before choosing **More info → Run anyway**. You can also [verify the installer](docs/en/guide.md#verify-the-installer).
3. Open Candyplay and drag a video into the window, or choose **Add folder** to import a whole series.

To look around before adding your videos, choose **View example library** on the welcome screen. Candyplay is available in English and Spanish.

## Documentation

- [Using Candyplay](docs/en/guide.md): library, calendar, player, shortcuts and customization
- [Smooth mode and upscaling](docs/en/picture.md)
- [MyAnimeList, AniList and Discord](docs/en/integrations.md)
- [Build, test and translate](docs/en/development.md)
- [Changelog](CHANGELOG.md)

If something doesn't work or you have an idea, [open an issue](https://github.com/Saicooh/candyplay/issues).

## Privacy

Your videos and file paths stay on your computer. To find covers and synopses, Candyplay reads the title from the file or folder name and sends it to AniList and, if you set it up, to TMDB. This includes videos that aren't anime. To label filler and recaps, it opens the series' public pages on MyAnimeList and AnimeFillerList. You can turn this off under **Settings → Library → Find series info automatically**.

If you connect MyAnimeList or AniList, Candyplay sends that service the anime ID, the number of episodes you've watched and the series status. When you first start or finish an anime, it also sends the corresponding date if it's missing from your list. **My lists** reads your account data. Saving an edit also sends any score, dates, rewatch count or notes you changed. Credentials are stored in Windows Credential Manager. Discord sharing is off by default. If you turn on episode thumbnails, Candyplay looks up the series on TVMaze. Candyplay only uploads a video frame to a public image host if you also enable **Upload a frame if there's no image**.

When you watch together, Candyplay connects to the room's server. Your name, photo, titles and messages are encrypted with a key that comes from the invitation. The server does see your IP address, the position in the video and when each person does something. [This is how much that protects](server/README.md#privacy).

Episodes you watch with **Play without history** stay off Discord and the Windows media controls, and don't count toward your MyAnimeList or AniList progress.

## License

Candyplay is free software under the [GPL-3.0](LICENSE). The licenses for mpv, FFmpeg and other components are in the app's folder, in `mpv\licencias` and `licencias.txt`.

The GPL doesn't cover the anime footage in the comparisons. See the [credits](docs/en/picture.md#credits).

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
