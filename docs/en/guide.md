# Using Candyplay

[Back to the README](../../README.md) &emsp; [Español](../es/guide.md)

When you first open Candyplay with an empty library, a tutorial shows you how to add a folder, resume an episode and save an anime for later. You can replay it under **Settings → About → View tutorial**.

Candyplay checks for a new version when it opens and every 6 hours while it stays open. If there is one, it tells you and keeps an **Update** button in the sidebar. You can turn this off in **Settings → About**.

After an update, Candyplay shows you what's new once, including highlights from any releases you skipped. Choose **Release history on GitHub** to open the full changelog in your browser.

**Settings → About → See what's new** shows all highlights, newest first. Choose **All release notes** to read the changes offline for each version, including releases before 0.8.0.

## Your library

**Home** has a banner for resuming a series, with your other shows under **Continue watching**. Select a thumbnail to play or a title to see the episodes. When 30 seconds or less remain, the banner lets you skip to the next consecutive episode if you have it. If the season total is known and its final episodes are missing, autoplay stops before the next season.

In the sample library, select **Episodes** and then **View details** to explore the episode information. The sample contains no video files.

In **Library** you can filter your series by status. Open one to see your progress by season, and show its episodes as a grid or a list. If you have several versions of an episode, you can switch between them without losing your place.

Above the episodes you'll see the score, genres and synopsis. Select **Synopsis** to read all of it. If the series is still airing, you'll also see how long until the next episode.

When you’re caught up, **Home** alerts you when the next episode airs. Only the latest release appears, for up to seven days or until you start watching. Once Candyplay finds the file, you can play it from the alert. Candyplay checks release dates by sending series IDs to AniList without sending your viewing progress. You can turn off **Episode alerts** or automatic series lookup in **Settings → Library**.

While Candyplay is open, even when minimized, Windows can also show the series and episode in a notification. Multiple releases at once get a single notification with the total. In **Settings → Library**, select **Test notification** or turn off **Windows notifications** to keep only the Home alert. If you’re watching a video, Candyplay waits until you leave the player.

When you finish a season, alerts continue with the next one. If you don't have its files yet and AniList lists a single TV or ONA sequel, select the alert to open its details. Paused shows don't generate alerts.

For continuously numbered files, choose **Detect seasons** in the series menu. Candyplay checks AniList for prequels and sequels. Review the proposal before applying it. Each part gets its own entry and the numbering is remembered for new files. If data is missing or there are multiple sequels, you can edit the numbers manually.

Candyplay labels **Canon**, **Filler**, **Mixed** and **Recap** episodes when automatic series lookup is enabled and the season has a MyAnimeList ID. To identify canon, filler and mixed episodes, Candyplay matches titles and air dates with [AnimeFillerList](https://www.animefillerlist.com/shows). MyAnimeList provides recap labels and covers episodes without a clear match. Candyplay caches labels for seven days and keeps them available offline.

Next to the season, choose **All episodes**, **Main episodes only** or **Filler and recaps only**. Mixed episodes contain part of the main story and count as main episodes. Episodes without labels are included too. To hide the labels and filter, turn off **Settings → Library → Label filler and recaps**.

The remaining main episode count includes unfinished episodes in your library, counting each episode once even if you have multiple copies. Choose **Edit episode label** from the episode menu to set **Canon**, **Mixed**, **Filler** or **Recap**. Your choice stays on this PC and takes precedence over the guide, even offline. Choose **Use episode guide** to remove the correction.

Under **Settings → Playback**, turn on **Play the next episode**, then **Skip filler and recaps** to skip them automatically. Labels can load while you watch. If they are still unavailable when the video ends, autoplay follows the usual order. This setting leaves the queue and the **Next** button unchanged. Skipped episodes stay in the episode list and out of **Continue watching**. Play them manually or turn off skipping to count them as unwatched again.

Skipping an episode leaves it unwatched in your library. If you sync your lists, the progress on those services can advance to the number of the next episode you watch.

If you've already watched part of a series, open the menu of the last episode you watched and choose **Mark watched up to here**. To complete the season, use **Mark the whole season** in the series menu. Before you confirm, you'll see how many episodes will be marked and can choose whether to update your AniList and MyAnimeList accounts too.

To use your own images, save `poster.jpg`, `banner.jpg` or `logo.png` in the folder with your videos. Candyplay shows them instead of the ones it downloads.

**History** lists what you've watched. You can back up or restore your library there.

### Collections, scenes and watch order

Open **Library → Collections and scenes → New collection**. Choose **Manual** to pick shows or **Smart** to save filters. For example, set a limit of 12 local episodes and pick the status for shows you haven't started yet. The selection updates with your library. You can also filter by genre when that information is available.

In **Favorite scenes**, click a thumbnail to jump back to the saved moment. Use the pencil to add or change a note. Deleting a scene or collection keeps your videos.

Open **Watch order** in a show's menu to see what's next and what's missing. Use **Add from library** to include movies and specials. In **Customize**, use the arrows to move titles and save a separate chronology if you know the story order.

Release order puts undated titles last. With metadata enabled and a linked show, **Find related titles on AniList** sends the AniList IDs of the linked titles in this order to AniList to look up dates and relationships. You can arrange everything by hand without sending that request.

### My year in anime

Open **My lists → Statistics** and choose **My library** if you have connected accounts. Pick a year and hover over a day to see minutes watched. The calendar uses daily activity recorded from this version onward and excludes private sessions. **Save card** creates a local PNG you can share yourself.

### Automatic backups

Candyplay backs up your library once a day while it is open, and the first time you open it with a new version. It keeps the backups from the last few days and some from earlier weeks in `%LOCALAPPDATA%\cl.jesscandy.candyplay\backups`. They don't include covers you chose yourself.

To recover your progress, select **Restore a backup** in **History** and choose one. Your collections, watch orders, favorite scenes and daily activity come back too. You'll see what changes before you confirm. If the library file is damaged or missing, Candyplay shows the backups when it opens.

The backups are on the same disk as your library. To keep one somewhere else, select **Save a backup** in **History**.

If a new version changes the library in a way that earlier ones can't use, they will ask you to update. Versions up to 0.7.0 don't check this.

### Folders

Add folders from your PC or your network in **Folders**. If a folder goes offline, your progress is still saved. If you moved it, select **Change location**. For a single file, open the episode menu and choose **Locate file**.

Enable **Refresh automatically** on each folder to monitor changes while Candyplay is open. The setting respects your choice of subfolders. Candyplay waits for files to stop changing and periodically checks disconnected drives.

### Missing episodes, extras and versions

Use **Library → Missing episodes** to see what’s missing from the furthest episode you’ve started or marked as watched. If you haven’t started the series, the list starts at the beginning. Turn on **Include episodes before my current progress** to review earlier gaps too. You can also select the count of available episodes on the series page. Locate moved files or retry disconnected folders. A season total you entered takes priority. Otherwise, with metadata enabled, Candyplay checks AniList for the latest aired episode of linked seasons.

In **Extras and versions**, find specials, OVAs, trailers, openings and endings. Use **Review versions** to confirm alternate copies of an episode or choose **Separate** and edit a file’s details. The files stay where they are.

### Fix a series

These options are in the series menu:

- **Series info and artwork** changes the match on AniList or TMDB.
- **Rename series** also merges two series when you give one the name of the other. You keep the progress from both.
- **Episodes in this season** sets the total when it's wrong.
- **Choose cover** uses an image of your own.

To fix the numbering, open the episode menu and choose **Edit series and number**. You can apply the change to the episodes after it too.

Videos that Candyplay couldn't place are in **Folders**, under **Files to identify**. This includes ambiguous numbers such as `Series - 12.5` or `Series - 12–13`. Updates preserve each file’s saved progress. Check its watched status before assigning a number. If several belong to the same series, select them to identify them together. Choose the series once and check each episode number. **Number in order** counts up from the first one.

None of this changes your files. **Hide from library** hides a series without losing its progress, and you can bring it back under **Library → Hidden**.

### Series info

Candyplay gets covers and synopses from AniList. To use TMDB as well, add your [read access token](https://developer.themoviedb.org/docs/authentication-application) under **Settings → Library**.

If you turn off **Find series info automatically** in the same section, Home stops showing online recommendations too.

## Explore and Calendar

In **Explore → Unseen sequels**, find released sequels to completed shows in your library linked to AniList. Candyplay excludes titles you already have, saved for later or added to a connected list. Select the bookmark to save a sequel.

**Explore** searches AniList by title and lets you browse by season, genre or rating, or see what is trending and coming soon. Open an anime to see your episodes, or select **Add folder** if Candyplay hasn't found any. **Plan to watch** saves it to a local list that is separate from your connected accounts.

If a search in your library finds nothing, you can run it again in Explore from the same screen.

Under **Top rated** you can switch between the AniList and MyAnimeList rankings without signing in. Each has its own ranks and scores. AniList can be filtered by genre and MyAnimeList by format (TV series, movies, OVAs or specials).

**Calendar** shows AniList broadcast times in your time zone, by week or by month. These are broadcast dates, so an episode listed there may not be in your library yet.

Candyplay requests MyAnimeList rankings without using your account. When you open an anime, it looks up the MyAnimeList ID on AniList to show a trailer and characters when available.

## Player

Open **More → Characters** for names and portraits during playback. Candyplay requests them from AniList when you open the panel. This requires a linked series, metadata enabled and private playback off.

Press `S` to choose the audio and subtitles. **Remember for this series** keeps those choices for future episodes, including the Spanish variant when the track specifies one.

With **Hide spoilers** on, the timeline only shows thumbnails up to the furthest point you've reached in the video.

To change the speed, open **More options → Speed** and drag the slider between 0.5× and 2×. The **−** and **+** buttons and the mouse wheel move it in steps of 0.05×. For steps of 0.01×, press `Tab` when the panel opens and use the arrow keys. You can save a starting speed in **Settings → Playback**.

### Sound and picture

Press `S` and turn on **Night mode** to soften sudden jumps in volume. Under **More options → Picture and performance → Smooth gradients**, pick a strength to reduce color bands in skies and shadows.

### Subtitles

Put subtitles next to the video or in a subfolder named `Sub`, `Subs`, `Subtitles`, `Subtítulos` or `Subtitulos`. Use the video name with an optional language tag. For example, for `Show - 01.mkv` you can use `Subs/Show - 01.es.srt` and `Subs/Show - 01.en.srt`. Candyplay skips ambiguous matches.

With one subtitle track active and another available, press `S` and open **Second subtitle**. Choose a track to reveal two independent position controls. The second track starts at the top to leave room for the first.

In the same panel you can load a subtitle file with **Add external file** and move the subtitles forward or back with **Sync**. If other files in the series come from the same release group, Candyplay offers to use that timing for all of them.

To change the size, color and outline, go to **Settings → Subtitles**. **Keep the original style** leaves subtitles that have their own design as they are.

### Intros and credits

Open **Intro and credits** from the series menu. Choose **Automatic**, **Manual**, or **Default** separately for each segment. Choices are saved immediately for all seasons. **Default** follows any changes you make in **Settings → Playback**.

In **Settings → Playback**, enable **Offer to skip intros and credits**. You can turn on **Automatically skip the opening**, **Automatically skip the ending**, or both. Both skips are manual by default. Rewind to watch a skipped segment. In rooms, skipping is always manual.

In **Settings → Playback → Skippable chapters**, enter comma-separated terms for openings, endings, previews and recaps. Clear a field to disable title matching for that category. Short tags like `OP`, `ED` and `PV` can have numbers.

If the video has chapters for the intro or credits, the button to skip them appears on its own. If a chapter identifies a mid-credits or post-credits scene, the skip ends before that scene. If it doesn't, open the series menu and choose **Intro and credits**. Candyplay compares the audio of the season's episodes to find the songs that repeat. It needs at least two episodes, and works better with more.

You can also mark the start and end yourself by pressing `K` in the player. Your marks take priority over the chapters and the audio.

### Next episode and queue

When an episode ends, Candyplay shows you the next one, or tells you which one is missing. Turn on **Play the next episode** in **Settings → Playback** to start it after an 8-second countdown.

To choose your own order, use **Add to queue** in the episode menu or drop videos onto the player. The queue is cleared when you close Candyplay. To keep it, open the queue, enter a name and choose **Save playlist**. Later you can load a playlist, append it to your queue or rename it. If a file is missing, the rest of the playlist is still available.

### Sleep timer and screenshots

When watching on your own, open **More options → Sleep timer**. Choose to pause or close Candyplay when the episode ends, before the next one starts. Turn off **At the end of this episode** to set a number of minutes instead. If you choose to put the PC to sleep or shut it down, you have 30 seconds to cancel with `Esc`.

In **More options → Captures and scenes**, copy the frame with or without subtitles or save a PNG with `C`. **Save favorite scene** keeps a thumbnail and timestamp in your library. This option is hidden during private playback.

### Play without history

Choose **Play without history** in the episode menu to watch without saving your progress. The episode stays off Discord, the Windows media controls and your connected lists. Candyplay still saves the skip marks and subtitle timing you change.

### Shortcuts

| Key      | Action                                                         |
| -------- | -------------------------------------------------------------- |
| `Ctrl+K` | Search your library                                            |
| `S`      | Choose audio and subtitles                                     |
| `O`      | Skip the intro or credits when Candyplay detects them          |
| `N`      | Go to the next episode                                         |
| `L`      | Open the episode list and playback queue                       |
| `A`      | Replay the last subtitled line                                 |
| `K`      | Mark the intro and credits                                     |
| `P`      | Search the subtitles without seeing dialogue from later scenes |
| `C`      | Save the current frame to `Pictures/Candyplay`                 |
| `W`      | Switch to a floating window                                    |
| `J`      | See who is in the room and copy the code                       |
| `Y`      | Open the room chat and write                                   |
| `F1`     | See all the player shortcuts                                   |

You can change them in **Settings → Shortcuts**. The keys for comparing picture modes are in [Smooth mode and upscaling](picture.md).

## Watch together

Several people can watch an episode at the same time, each on their own PC and with their own file. When someone pauses, skips or changes the episode, the other players do the same.

1. Open **Watch together**, enter your name and press **Create room**. You can also choose **Watch together** in an episode's menu.
2. Click **Copy code** and send it. The other person pastes it under **Have a code?**.
3. Choose a series and an episode on the same screen. Candyplay finds each person's copy on their PC, and playback starts once everyone has loaded it.

To add a photo or change your color, click the circle next to your name. Inside a room, click your name in the list of people. After choosing a photo, drag it or use the arrow keys to position it. Adjust the zoom with the mouse wheel or slider and click **Use photo**. **Cancel** keeps your previous photo.

Candyplay shrinks the square crop to 320 × 320 pixels and 16 KB at most. It can take about 20 seconds to reach the others. The people in the room see it, in the player too. Someone waiting at the door shows only as an initial, and earlier versions of Candyplay don't show photos.

Rooms use Candyplay's server by default. To use [your own server](../../server/README.md), click **Room server** in **Watch together** and enter its address. The code you copy will include that address. Clear the field to switch back to Candyplay's server.

In **Options**, whoever runs the room decides whether the code is enough to get in or each person needs approval, and who controls the video. Before the episode starts they can also turn on **Start when everyone is ready**, and it will wait until each person presses **I can start now**.

If Candyplay can't find the episode in your library, you can pick the file yourself. If your copy has a different length from the group's, Candyplay tells you, because you may not stay in step.

In **Room queue**, press **Add episodes**, pick episodes from one or more series and press **Done**. When the current episode ends, the first one in the queue plays next. Drag episodes or use the arrows to reorder them, remove them or check who added them. Your personal queue stays intact. The host can choose **Options → Who can edit the queue**.

Press the count next to an episode to see who has a copy. Candyplay automatically tells the group which queued episodes are available in your visible library. This information is encrypted. File paths stay on your PC. If you hide a series, its episodes stop counting as available.

In **Options**, the host can turn on **Pause when someone disconnects** and **Pause when someone closes the player** separately. Both are off by default. With **Resume when everyone returns**, the group waits up to 60 seconds by default. You can set the limit to anything from 5 to 300 seconds. When time runs out, playback continues if anyone is ready. A manual pause lasts until someone presses play.

If your copy has two extra seconds of intro, for example, press `J` and set **My video offset** to +2 s. You can adjust it in steps of 0.1 or 1 second and reset it to zero. This only affects your copy and resets when you close the file or change episodes.

If someone jumps to the wrong spot, you have eight seconds to press **Undo seek** on the video. You can also open `J` or press **Undo last seek** in the room while it's still the last seek in that episode. Anyone who can control playback can undo it.

Update Candyplay and the room server to use the queue, automatic pauses and undo. People on older versions may appear as **Unconfirmed** in the queue.

The chat and the reactions are in the player. Press `Y` to open the chat and write. `Enter` sends the message and `Esc` closes the chat. While it is open, the controls only appear when you move the mouse to the top or bottom edge. Keys `1` to `6` send reactions, and repeating one adds to its count. To change those six, click the icon next to them in the chat or **Reactions** in **Watch together**. Only people with version 1.0.2 or later see the new ones. Press `J` to see who is there or copy the code. Closing the player doesn't take you out of the room, and you can go back to the episode.

Each person chooses their own subtitles, volume and picture modes. If you own Lossless Scaling and it doesn't show up, open **More → Picture and performance → Smoothness** in the player to see why.

The speed is the same for everyone and doesn't change the one in your settings. **Play without history** is never shared with the room.

A room ends when its host closes it, a few minutes after it empties, or after 24 hours.

## Customization

In **Settings → Appearance** you can choose a light or dark theme, an accent color and a player style: Midnight, Sakura, Candy Pop or Manga. **Customize controls** lets you add, hide and reorder the player's buttons.

## Report a problem

In **Settings → About → Error report** you can view and save a text file with recent errors, your Windows version, graphics card, library size and the settings you changed. Candyplay removes titles, paths and account details, and does not send the report anywhere. Check it, then attach it to a [GitHub issue](https://github.com/Saicooh/candyplay/issues/new).

## Verify the installer

From version 0.6.0 on, you can use the [GitHub CLI](https://cli.github.com/) to check that GitHub built the installer from this repository:

```powershell
gh attestation verify <installer> --repo Saicooh/candyplay
```
