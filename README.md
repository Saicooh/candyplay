<h1 align="center">Candyplay</h1>
<p align="center">Organize and play your anime collection on Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Download for Windows</b></a> · <a href="README.es.md">Español</a></p>

![The camera moves in on Saiki as he turns his head. His hair and the rims of his glasses look sharper with Anime4K on the right.](.github/assets/comparison.webp)

<p align="center"><sub>Watch the rims of Saiki’s glasses. Normal upscaling is on the left and Anime4K (A + A, UL) is on the right.<br>Both sides show the same crop from episode 1, upscaled from 720p to 4K.</sub></p>

- Groups your videos by series and season without moving or renaming them.
- Picks up each episode where you left it, even if you switch to another version of the file.
- Finds the intros and credits that repeat between episodes and offers to skip them.
- Searches for a line in the subtitles without showing dialogue from scenes you haven't reached.
- Can show the episode you're watching on [Discord](#discord-rich-presence).
- Upscales videos with ArtCNN, Anime4K, FSR, NIS or SGSR. [Compare 1080p to 4K upscaling](#upscaling).
- Makes motion smoother with [Lossless Scaling](https://store.steampowered.com/app/993090/) if you have it installed. [Compare 24, 96 and 120 fps](#smooth-mode).

![Example library in Candyplay, with the current episode and the series in progress](.github/assets/candyplay.en.webp)

## Install

1. Download the file ending in `-setup.exe` from the [latest release](https://github.com/Saicooh/candyplay/releases/latest) and open it. You need 64-bit Windows 10 or 11.
2. Windows may warn you that it doesn't recognize the app, because the installer isn't signed with a paid certificate. Choose **More info → Run anyway**.
3. Open Candyplay and drag a video into the window, or choose **Add folder** to bring in a whole series.

The download is about 21 MB and takes up 65 MB once installed. The player is included, so you don't need mpv or any codecs.

When there is a new version, an **Update** button appears in the sidebar. Candyplay checks GitHub on startup, and you can turn that off in **Settings → Library**.

## Smooth mode

Smooth mode adds frames between the ones in the video. Turn it on in **Settings → Playback → Picture mode**, or press `I` while watching.

### Normal speed · 24 vs. 120 fps

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>Follow the lines on the building during the fight. Both sides play at 1×, with the original at 24 fps on the left and LSFG 4 at 120 fps on the right.<br>To see all 120 fps, use a display set to 120 Hz or higher.</sub></p>

### Half speed · 24 vs. 96 fps

![The camera moves toward Gojo as he walks through the courtyard. The paving stones move in steps on the left and more smoothly on the right.](.github/assets/motion.webp)

<p align="center"><sub>Follow the lines between the paving stones as the camera moves in. The original runs at 24 fps on the left. LSFG 4 brings it to 96 fps on the right.<br>The WebP plays both sides at half speed (12 and 48 fps) so you can see the extra frames.</sub></p>

If you have Lossless Scaling on Steam, Candyplay finds it by itself and uses it to generate one image for each refresh of your display. You don't need to open it or set it up. Without it, with HDR videos or if the graphics card can't keep up, Candyplay uses mpv's interpolation.

Candyplay reads the Lossless Scaling files where they are installed and doesn't copy them. In **Settings → Playback → Upscaling and smoothness** you can choose between LSFG 4, LSFG 3.1 and LSFG 3.1 light, or stop using it. Press `R` while watching to compare them on the same scene.

**Show FPS**, in the same section, displays the frame rate of the video and the one you see, for example 24 / 240.

## Upscaling

![A box marks Gojo’s eye. The close-up on the right cycles through Normal upscaling, FSR 1 and ArtCNN.](.github/assets/upscaling.webp)

<p align="center"><sub>Watch Gojo’s eyelashes as the close-up on the right cycles through Normal, FSR 1 and ArtCNN (Sharp).<br>All three use the same frame from the Jujutsu Kaisen opening, upscaled from 1080p to 4K.</sub></p>

- Crisp and Sharp use [ArtCNN](https://github.com/Artoriuz/ArtCNN) when both width and height increase by more than 30%, for example from 1080p to 1440p or 4K.
- FSR, NIS and SGSR use upscaling algorithms from AMD, NVIDIA and Qualcomm. They work on graphics cards from any brand.
- [Anime4K](https://github.com/bloc97/Anime4K) can refine lines even when you play a 1080p video on a 1080p screen. Mode C only works when upscaling.

Change it in **Settings → Playback → Upscaling and smoothness** or, while watching, in **More options → Upscaling**. The options of each one are there too, such as the sharpness of FSR or the mode of Anime4K.

The first time you use an upscaler, Candyplay needs a few seconds to prepare it. If the graphics card can't keep up, it goes back to normal upscaling.

## Discord Rich Presence

1. Open the Discord desktop app and allow activity sharing in its privacy settings.
2. In Candyplay, turn on **Settings → Playback → Show what I watch on Discord**.
3. Choose **Test connection** to check that Discord responds without posting anything. Save your changes and play an episode.

Your profile shows the series title with `S2E5 · Episode title` underneath. When the episode title is missing or **Hide spoilers** conceals it, you'll see just `S2E5`. Movies show the year when available. Hover over the play or pause icon on the poster to see the video resolution. Pausing hides the progress bar and keeps both lines in place.

When Candyplay finds a match on AniList or TMDB, it can show the public poster and a button linking to the listing. If there's no poster, you'll see the Candyplay logo.

Sharing is off by default. During playback, uncheck **More options → Show on Discord** to hide your activity until you return to the library while still saving your progress.

**Play without history** and unidentified videos stay off Discord. Candyplay clears the activity when the video ends or you close it. It never uploads screenshots, local covers or file paths.

## Privacy

Your videos and your history stay on your computer. Candyplay sends the titles of your series to AniList and, if you set it up, to TMDB, to find covers and synopses. The update check only asks GitHub for the latest version. Candyplay only shares what you're watching if you enable [Discord Rich Presence](#discord-rich-presence).

In **Settings → Library** you can turn off the automatic search or add your [TMDB read access token](https://developer.themoviedb.org/docs/authentication-application).

## Languages

Candyplay is in English and Spanish, and follows the language of Windows unless you choose one in **Settings → Appearance**.

To add another one, copy [`locales/en.json`](locales/en.json) with the code of the language, such as `locales/fr.json`, and translate the texts. The language appears in Settings with no other changes. `npm.cmd test` tells you if a text is missing.

## Build it yourself

You need Node.js with npm and the [Tauri tools for Windows](https://v2.tauri.app/start/prerequisites/). Open PowerShell in the project folder and run:

```powershell
npm.cmd ci
npm.cmd run release
```

The app is left in `build\Candyplay`, next to its installer.

The first time, Candyplay's own version of [mpv](https://mpv.io/) is built with [this recipe](scripts/mpv/build.sh). It takes a few minutes, uses about 3 GB in `.tools` and doesn't work if the project path has spaces or accents. If it fails, a ready-made mpv is downloaded, which can't use Lossless Scaling.

<details>
<summary>Development and tests</summary>

Use `npm.cmd run desktop` to open the app in development mode. These are the checks and tests:

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

To publish a version, change the number in `package.json` and push a tag with the same number, such as `v0.2.0`. GitHub builds the installer and creates the release.

</details>

## Coming later

- Sync your progress with MyAnimeList and AniList.

## License

Candyplay is free software under the [GPL-3.0](LICENSE). The licenses of mpv, FFmpeg and the other components are installed with the app, in `mpv\licencias` and `licencias.txt`.

The comparisons contain no audio. Candyplay’s GPL license does not cover the footage from these series.

- [The Disastrous Life of Saiki K.](https://www.saikikusuo.com/season1/), season 1, episode 1. © 麻生周一／集英社・PK学園
- [“Ao no Sumika,” the first opening of Jujutsu Kaisen Season 2](https://jujutsukaisen.jp/news/20230707_02.php), published by TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
