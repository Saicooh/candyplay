# Using Candyplay

[Back to the README](../../README.md) · [Español](../es/guide.md)

When you first open Candyplay with an empty library, a tutorial shows you how to add a folder, resume an episode and save an anime for later. You can replay it under **Settings → About → View tutorial**.

## Your library

**Home** has a banner for resuming a series, with your other shows under **Continue watching**. Select a thumbnail to play or a title to see the episodes. When 30 seconds or less remain, the banner lets you skip to the next consecutive episode if you have it.

In **Library** you can filter your series by status. Open one to see your progress by season. If you have several versions of an episode, you can switch between them without losing your place.

To use your own images, save `poster.jpg`, `banner.jpg` or `logo.png` in the folder with your videos. Candyplay shows them instead of the ones it downloads.

**History** lists what you've watched. You can back up or restore your progress there.

### Series info

Candyplay gets covers and synopses from AniList. To use TMDB as well, add your [read access token](https://developer.themoviedb.org/docs/authentication-application) under **Settings → Library**.

If you turn off **Find series info automatically** in the same section, Home stops showing online recommendations too.

## Explore and Calendar

**Explore** searches AniList by title and lets you browse by season, genre or rating. Open an anime to see your episodes, or select **Add folder** if Candyplay hasn't found any. **Plan to watch** saves it to a local list that is separate from your connected accounts.

Under **Top rated** you can switch between the AniList and MyAnimeList rankings without signing in. Each has its own ranks and scores. AniList can be filtered by genre and MyAnimeList by format (TV series, movies, OVAs or specials).

**Calendar** shows AniList broadcast times in your time zone, by week or by month. These are broadcast dates, so an episode listed there may not be in your library yet.

Candyplay requests MyAnimeList rankings without using your account. When you open an anime, it looks up the MyAnimeList ID on AniList to show a trailer and characters when available.

## Player

Press `S` to choose the audio and subtitles. **Remember for this series** keeps those choices for future episodes.

To change the speed, open **More options → Speed** and drag the slider between 0.5× and 2×. The **−** and **+** buttons and the mouse wheel move it in steps of 0.05×. For steps of 0.01×, press `Tab` when the panel opens and use the arrow keys. You can save a starting speed in **Settings → Playback**.

### Shortcuts

| Key      | Action                                                         |
| -------- | -------------------------------------------------------------- |
| `Ctrl+K` | Search your library                                            |
| `S`      | Choose audio and subtitles                                     |
| `O`      | Skip the intro or credits when Candyplay detects them          |
| `N`      | Go to the next episode                                         |
| `L`      | Open the episode list and playback queue                       |
| `A`      | Replay the last subtitled line                                 |
| `P`      | Search the subtitles without seeing dialogue from later scenes |
| `C`      | Save the current frame                                         |
| `W`      | Switch to a floating window                                    |
| `F1`     | See all the player shortcuts                                   |

You can change them in **Settings → Shortcuts**. The keys for comparing picture modes are in [Smooth mode and upscaling](picture.md).

## Verify the installer

From version 0.6.0 on, you can use the [GitHub CLI](https://cli.github.com/) to check that GitHub built the installer from this repository:

```powershell
gh attestation verify <installer> --repo Saicooh/candyplay
```
