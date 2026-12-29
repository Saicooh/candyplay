<h1 align="center">Candyplay</h1>
<p align="center">Organize and play your anime collection on Windows.</p>
<p align="center"><a href="https://github.com/Saicooh/candyplay/releases/latest"><b>Download for Windows</b></a> · <a href="README.es.md">Español</a></p>

Candyplay groups your videos by series and season without moving or renaming your files. On the **Home** screen, choose **Continue** to pick up where you left off.

![Candyplay home screen showing the current episode and series in progress](.github/assets/candyplay.en.webp)

## Your library

When you first open Candyplay with an empty library, the tutorial shows you how to add a folder, resume an episode and save an anime for later. Replay it under **Settings → About → View tutorial**.

On **Home**, resume a series from the banner or find your other shows under **Continue watching**. Select a thumbnail to play or a title to see episodes. With 30 seconds or less remaining, you can skip to the next available consecutive episode from the banner.

**Explore** searches AniList. Type a title and press **Enter**, or browse by season, genre or rating. Open a title to see your episodes. If Candyplay finds none, select **Add folder** and choose where you keep your videos. You can also save the anime to **Plan to watch**, a local list separate from your connected accounts.

In **Explore → Top rated**, switch between **AniList** and **MyAnimeList** without signing in. Each service shows its own ranks and scores. Filter AniList by genre or MyAnimeList by format (TV series, movies, OVAs or specials).

**Calendar** shows AniList broadcast times in your time zone. Switch between **Week** and **Month** without losing your selected day. In month view, select the month heading to choose a different month, then the year to browse by decade. Select **Today** to return to the current date. An airing does not mean a local file is available.

If a request takes more than five seconds, you can keep waiting or select **Retry**. Turning off automatic metadata lookup under **Settings → Library** also turns off online recommendations on Home.

- Filter series by status in **Library** or press `Ctrl+K` to search by title, file name or folder.
- Open a series to see your progress by season. **Hide spoilers** keeps titles and images out of view for episodes you haven't started.
- To use your own images, save `poster.jpg`, `banner.jpg` or `logo.png` in the folder with your videos. Candyplay shows them instead of the ones it downloads.
- If you have several versions of an episode, you can switch between them without losing your place.
- In **History**, you can see what you've watched and back up or restore your progress.

## While you watch

Press `S` to choose your audio and subtitles. Select **Remember for this series** to keep those choices for future episodes.

Under **More options → Speed**, drag the slider between **0.5× and 2×** or select **1×** to return to normal speed. The **−** and **+** buttons and mouse wheel adjust the speed in steps of 0.05×. For 0.01× steps, press `Tab` when the panel opens and use the arrow keys. You can save your starting speed in **Settings → Playback**.

| Key  | Action                                                          |
| ---- | --------------------------------------------------------------- |
| `O`  | Skip the intro or credits when Candyplay detects them.          |
| `A`  | Replay the last subtitled line.                                 |
| `P`  | Search the subtitles without seeing dialogue from later scenes. |
| `L`  | Open the episode list and playback queue.                       |
| `F1` | See the player shortcuts.                                       |

<details>
<summary>Picture settings and comparisons for Smooth mode and upscaling</summary>

### Smooth mode

Choose a mode and turn on the FPS counter under **Settings → Picture and performance**. The in-player counter shows whether you’re using Original, mpv or Lossless Scaling.

Press `I` to switch between Original and Smooth. Press `R` to replay the last ten seconds in the other mode and see the difference.

[Lossless Scaling](https://store.steampowered.com/app/993090/) is optional. If you installed it through Steam, Candyplay uses it automatically when supported.

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>Normal speed, with 24 fps on the left and 120 fps on the right using Lossless Scaling. To see all 120 fps, set your display to 120 Hz or higher.</sub></p>

![As the camera moves toward Gojo, the paving stones move in steps on the left and more smoothly on the right.](.github/assets/motion.webp)

<p align="center"><sub>At half speed, it's easier to see the difference between 24 fps (left) and 96 fps (right).</sub></p>

### Upscaling

Open **More options → Picture and performance → Upscaling** while watching an episode. When upscaling a 720p video, try **Crisp** to bring out fine lines or **Sharp** for bolder outlines. Both use [ArtCNN](https://github.com/Artoriuz/ArtCNN).

![The close-up of Gojo’s eye cycles through normal upscaling, FSR 1 and ArtCNN.](.github/assets/upscaling.webp)

<p align="center"><sub>Compare Gojo’s eyelashes in the same 1080p frame upscaled to 4K with Normal, FSR 1 and Sharp.</sub></p>

[Anime4K](https://github.com/bloc97/Anime4K) can sharpen lines even when the video and your screen have the same resolution.

![Saiki’s hair and the rims of his glasses look sharper with Anime4K on the right.](.github/assets/comparison.webp)

<p align="center"><sub>From 720p to 4K. Normal upscaling on the left, Anime4K on the right.</sub></p>

</details>

## Install

You'll need 64-bit Windows 10 or 11. Candyplay comes with its own player.

1. Download the file ending in `-setup.exe` from the [latest release](https://github.com/Saicooh/candyplay/releases/latest) and open it.
2. If Windows doesn't recognize the app, check that the installer came from Candyplay's official release page before choosing **More info → Run anyway**.
3. Open Candyplay and drag a video into the window or choose **Add folder** to import a whole series.

To explore Candyplay before adding your videos, choose **View example library** on the welcome screen.

You can switch between English and Spanish in **Settings → Appearance**.

From version 0.6.0 on, you can check that GitHub built the installer from this repository with the [GitHub CLI](https://cli.github.com/):

```powershell
gh attestation verify <installer> --repo Saicooh/candyplay
```

## Optional integrations

### MyAnimeList and AniList

Candyplay updates each connected list when you finish a new episode. If the service knows the episode count, Candyplay marks the series as completed when you finish the last episode.

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the player. You can connect both accounts.

<details>
<summary>How syncing works and how to fix missing updates</summary>

If you skip episode 6 and finish episode 7, your list will show 7 episodes watched. If you've already reached episode 8, your progress will stay at 8.

Candyplay doesn't import your list or upload your existing watch history. Rewatching an episode or marking it as watched manually won't change your list.

If you watch offline, Candyplay tries again when you're back online. Each account has its own pending updates. **Disconnect** discards pending updates for that account and leaves the list as it is.

**If a season isn't updating**

In **Settings → Integrations**, select the pending season and choose the correct AniList entry. Check that your episode numbers match the ones the service uses for that season.

Candyplay skips season 0 specials, unidentified videos and seasons set to **Local files only**.

If AniList access expires, choose **Renew access** and authorize the same account again to keep your pending updates.

**Disconnect** deletes the access saved on your PC. To revoke it on AniList or MyAnimeList too, remove Candyplay in that account's settings.

</details>

### Discord Rich Presence

Sharing is off by default. To turn it on, allow activity sharing in the Discord desktop app. In Candyplay, enable **Settings → Integrations → Show what I watch on Discord** and save your changes.

Your profile shows `S2E5 · Episode title` under the series name. If you turn on **Hide spoilers** or the episode has no title, you'll see just `S2E5`. Videos without a match on AniList or TMDB appear as "Watching a video".

Turn on **Hide activity when paused** in **Settings → Integrations** to hide the series from Discord while the video is paused. It will reappear when you resume playback.

Uncheck **More options → Show on Discord** to hide your activity until you return to the library. Candyplay will still save your progress.

## Privacy

Your videos and file paths stay on your computer. To find covers and synopses, Candyplay reads the title from the file or folder name and sends it to AniList and, if you set it up, to TMDB. This includes videos that aren't anime.

When you choose MyAnimeList rankings, Candyplay requests the selected page and format without using your account. When you open a title, Candyplay looks up the MyAnimeList ID on AniList to show a trailer and characters when available.

In **Settings → Library**, you can turn off **Find series info automatically** or add your [TMDB read access token](https://developer.themoviedb.org/docs/authentication-application). Find the version and update settings under **Settings → About**.

Candyplay sends the anime ID, the number of episodes you've watched and the series status to each [list you connect](#myanimelist-and-anilist). Credentials are stored in Windows Credential Manager.

Episodes you watch with **Play without history** stay off [Discord](#discord-rich-presence) and the Windows media controls. They don't count toward your MyAnimeList or AniList progress.

<details>
<summary>Build, test and translate Candyplay</summary>

You'll need Node.js with npm and the [Tauri tools for Windows](https://v2.tauri.app/start/prerequisites/). Run these commands in PowerShell from the project folder.

```powershell
npm.cmd ci
npm.cmd run release
```

You'll find the app in `build\Candyplay` and the installer in `build`.

The first build compiles [mpv](https://mpv.io/) with [this script](scripts/mpv/build.sh) and uses about 3 GB in `.tools`. Avoid spaces and accented characters in the project path. If compilation fails locally, the build falls back to a version of mpv without Lossless Scaling support.

Run `npm.cmd run desktop` to open Candyplay in development mode.

**Tests**

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

**Translations**

Translate a copy of [`locales/en.json`](locales/en.json) and save it under the language code, such as `locales/fr.json`. Run `npm.cmd test` to check for missing translations.

**Releases**

To enable sign-in, register each client once and save its public client ID as a GitHub Actions secret. MyAnimeList rankings also use `CANDYPLAY_MAL_CLIENT_ID`.

| Client | Redirect URL | GitHub Actions secret |
| --- | --- | --- |
| MyAnimeList (app type `other`) | `http://127.0.0.1:52841/callback` | `CANDYPLAY_MAL_CLIENT_ID` |
| [AniList](https://anilist.co/settings/developer) | `http://127.0.0.1:52842/callback` | `CANDYPLAY_ANILIST_CLIENT_ID` |

For local builds, set the same environment variables or add them to the `[env]` section of `.cargo/config.toml`. Never include a Client Secret or personal tokens in a build.

To publish a release, update the version in npm and Cargo, add the release notes to [CHANGELOG.md](CHANGELOG.md) and push a matching tag, such as `v0.3.0`. GitHub builds and publishes the installer. Save the update signing key as `TAURI_SIGNING_PRIVATE_KEY` in a `release` environment that only accepts `v*` tags and requires your approval. Don't keep a copy in the repository secrets.

</details>

## License

Candyplay is free software under the [GPL-3.0](LICENSE). You'll find the licenses for mpv, FFmpeg and other components in `mpv\licencias` and `licencias.txt`.

The comparisons have no audio. Candyplay’s GPL license does not cover the footage from these series.

- [The Disastrous Life of Saiki K.](https://www.saikikusuo.com/season1/), season 1, episode 1. © 麻生周一／集英社・PK学園
- [“Ao no Sumika,” the first opening of Jujutsu Kaisen Season 2](https://jujutsukaisen.jp/news/20230707_02.php), published by TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.

<img src="public/tmdb.svg" width="90" alt="TMDB">

This product uses the TMDB API but is not endorsed or certified by TMDB.
