<h1 align="center">Candyplay</h1>
<p align="center">Organize and play your anime collection on Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Download for Windows</b></a> · <a href="docs/en/guide.md">Guide</a> · <a href="README.es.md">Español</a></p>

Candyplay groups the videos on your PC by series and season without moving or renaming them. It finds covers and synopses, remembers where you stopped and comes with its own player, built on [mpv](https://mpv.io/).

![Candyplay home screen with a Frieren episode ready to continue, other series in progress and today's broadcasts](.github/assets/candyplay.en.webp)

## Features

- Pick up any series where you left off, or press `Ctrl+K` to search your library by title, file name or folder.
- Browse AniList and MyAnimeList rankings, and see when new episodes air in your time zone. You don't need an account.
- Skip intros and credits when Candyplay detects them.
- Search the subtitles or replay the last line. **Hide spoilers** covers the titles and images of episodes you haven't started.
- Smooth out motion with mpv or [Lossless Scaling](https://store.steampowered.com/app/993090/), and sharpen low-resolution videos with [ArtCNN](https://github.com/Artoriuz/ArtCNN), [Anime4K](https://github.com/bloc97/Anime4K) or FSR 1.
- Update your MyAnimeList and AniList progress when you finish an episode, and show what you're watching on Discord. Both are optional.

![Saiki’s hair and the rims of his glasses look sharper with Anime4K on the right.](.github/assets/comparison.webp)

<p align="center"><sub>From 720p to 4K. Normal upscaling on the left, Anime4K on the right. <a href="docs/en/picture.md">See more comparisons</a>.</sub></p>

## Install

You'll need 64-bit Windows 10 or 11.

1. Download the file ending in `-setup.exe` from the [latest release](https://github.com/Saicooh/candyplay/releases/latest) and open it.
2. If Windows doesn't recognize the app, check that the installer came from that page before choosing **More info → Run anyway**. You can also [verify the installer](docs/en/guide.md#verify-the-installer).
3. Open Candyplay and drag a video into the window, or choose **Add folder** to import a whole series.

To look around before adding your videos, choose **View example library** on the welcome screen. Candyplay is available in English and Spanish.

## Documentation

- [Using Candyplay](docs/en/guide.md): library, calendar, player and shortcuts
- [Smooth mode and upscaling](docs/en/picture.md)
- [MyAnimeList, AniList and Discord](docs/en/integrations.md)
- [Build, test and translate](docs/en/development.md)
- [Changelog](CHANGELOG.md)

If something doesn't work or you have an idea, [open an issue](https://github.com/Saicooh/candyplay/issues).

## Privacy

Your videos and file paths stay on your computer. To find covers and synopses, Candyplay reads the title from the file or folder name and sends it to AniList and, if you set it up, to TMDB. This includes videos that aren't anime. You can turn this off under **Settings → Library → Find series info automatically**.

If you connect MyAnimeList or AniList, Candyplay sends that service the anime ID, the number of episodes you've watched and the series status. Credentials are stored in Windows Credential Manager. Discord sharing is off by default.

Episodes you watch with **Play without history** stay off Discord and the Windows media controls, and don't count toward your MyAnimeList or AniList progress.

## License

Candyplay is free software under the [GPL-3.0](LICENSE). The licenses for mpv, FFmpeg and other components are in the app's folder, in `mpv\licencias` and `licencias.txt`.

The GPL doesn't cover the anime footage in the comparisons. See the [credits](docs/en/picture.md#credits).

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
