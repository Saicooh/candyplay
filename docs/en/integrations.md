# MyAnimeList, AniList and Discord

[Back to the README](../../README.md) &emsp; [Español](../es/integrations.md)

## MyAnimeList and AniList

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the app. You can connect both accounts.

By default, Candyplay updates your lists when you reach 80% of a new episode, even if you skipped ahead. Set **Video progress** to a value between 10% and 100%. Choose **Save** to apply it to future playback. Pending updates keep the percentage you used when you watched the episode.

Your library marks the episode as watched when it ends. If you close it earlier, you can resume where you left off.

### Compare the library and your lists

With one or both accounts connected, open **Settings → Integrations → Sync lists**. Candyplay compares the IDs of each season against your lists. Local progress counts consecutive watched episodes starting at episode one. If you skip episode 2 and watch 1 and 3, the counter reaches 3. Episode 2 stays unwatched in Candyplay and is excluded from imports while marked as skipped. If the numbering differs, open the series menu in **Library** and choose **Detect seasons** before comparing.

You'll see a summary of what will change in Candyplay, MyAnimeList and AniList, using the highest progress for each series. Uncheck a place to leave it alone, then click **Update**. To decide series by series, open **Review all series one by one**, where **Use progress from** lets you pick another source. If it's lower, the series is unchecked and you're warned that progress on an account will go down. Series that would only add unwatched files to a list, or that differ only in status, are listed there unchecked. Scores, notes, dates and rewatch counts stay intact. Candyplay only marks unstarted episodes.

To review player updates, enable **Confirm before sending** and save your settings. Under **Integrations** you can send or discard the latest progress per season for each account. Discarding an update keeps your local history intact.

If only one account marks a series as **Rewatching**, Candyplay skips the series even if you've finished it in your library. When both accounts are rewatching, you can compare their progress with each other. Local history stays out of that comparison.

Candyplay skips uncertain matches, incompatible episode counts and entries that changed on the destination account since the comparison. Stopping the sync keeps any changes already saved.

### Choose what to watch

**My lists** opens on **Watching**. Search for a series, select an account or switch between list and grid views. If both accounts have the same series, you can compare their progress. The main play button resumes from your local history. If either account points to a different episode and you have the file, you can play it from that account's row.

In **Explore** and **Calendar**, **On my lists** matches either account. Filters apply to the current results page or day. In the calendar, **On my PC** checks that you can play that exact episode of that season.

Open **Surprise me** from **Library** or **My lists**. Choose planned series, series you're watching or both, then spin the wheel. Each round includes up to eight series with playable files. Planned series need the first episode. You can spin again or play the result.

### Edit an anime

Right-click a cover in **My lists**, **Explore** or **Calendar**. In **Library**, open the series menu and choose **My lists**. Select **+1** to add an episode or enter the total you've watched. Rate the anime using each account's scoring scale. Open **More options** to edit dates, rewatch count and notes.

Choose **Plan to watch**, **Watching**, **Paused**, **Dropped**, **Completed** or **Rewatching**. Select **Save** in the row for the account you want to update. If you see **Not on list**, saving a status adds the anime to that account. Saving **Completed** also marks every episode as watched on that account if the service knows the episode count. Manual changes leave your local history and **Plan to watch** list untouched.

If a season shows **No matching entry**, choose **Series info and artwork** and select the correct AniList entry. Some AniList entries have no MyAnimeList equivalent.

Use **Episodes watched** to raise or lower the count. If you reduce it on a completed series with a known episode count, the status changes to **Watching**. You can choose another status before saving.

**Your score** uses each account's rating scale. To clear it, select **No score** or erase the number.

Saving requires an internet connection. If the entry changes while you edit, select **Retry** to reload it before editing again.

### Sync history

Open **Settings → Integrations → Sync history** to review the last 20 changes per account and the last 20 imports into Candyplay. This includes playback updates and changes you applied when comparing lists. They stay in memory until you close Candyplay. Disconnecting an account clears its update history.

Select **Undo** and confirm the destination. For multiple changes to the same series on one account, start with the most recent. Candyplay checks that the progress and entry still match. Undoing an import marks the imported episodes as unwatched again. If any of them has changed, the entire import stays in place.

### Undo an automatic update

Select **Undo** in the notification or in **My lists**. You can also review the last update for each account in **Settings → Integrations**. Confirm on the account you want to change. If the anime was already on your list, Candyplay restores the previous status and progress and removes any dates it added in that update. If Candyplay just added it, you'll see **Remove from list** instead. Your local history stays the same.

### When you finish a series

If syncing completes an unrated series, you can select **Rate** or dismiss the prompt when you return from the player. **What to watch next** opens the anime page with sequels and recommendations from AniList. You can save a series you don't have yet to **Plan to watch**.

Under **My lists → Statistics**, local playback time counts from this update and excludes pauses, buffering and private playback. Each account shows a separate estimate based on known episode lengths and watch counts.

### What gets synced automatically

When you reach your chosen percentage in episode 1 of a series with no previous progress, Candyplay records the start date. If the service knows the episode count, Candyplay records the finish date when you reach that percentage in the last episode. For a single-episode anime, it records both dates. Candyplay keeps existing dates on each account and skips rewatches.

If you skip episode 6 and watch episode 7, your list will show 7 episodes watched. If you've already reached episode 8, your progress will stay at 8.

Candyplay fetches your lists when you open them or filter by them and keeps them in memory. Your existing watch history stays on your PC. Rewatching an episode or marking it as watched manually in your library won't change your lists.

If you watch offline, Candyplay syncs when you're back online and keeps the local date you watched each episode. Each account has its own pending updates.

### If a season isn't updating

In **Settings → Integrations**, select the pending season and choose the correct AniList entry. Check that your episode numbers match the ones the service uses for that season.

Candyplay skips season 0 specials, unidentified videos and seasons set to **Local files only**.

If access expires, choose **Renew access** in **Settings → Integrations** and authorize the same account again to keep your pending updates.

### Disconnect an account

**Disconnect** deletes the access saved on your PC and discards that account's pending updates. Your list stays as it is. To revoke access on AniList or MyAnimeList too, remove Candyplay in that account's settings.

## Discord Rich Presence

Sharing is off by default. To turn it on, allow activity sharing in the Discord desktop app. In Candyplay, enable **Settings → Integrations → Show what I watch on Discord** and save your changes.

Your profile shows `S2E5: Episode title` under the series name. If you turn on **Hide spoilers** or the episode has no title, you'll see just `S2E5`. Videos without a match on AniList or TMDB appear as "Watching a video".

In a room, it shows `S2E5 · In a room` and the number of people. The episode title moves to the image text.

Under **Anime link**, choose **AniList** (default) or **MyAnimeList**. Discord shows one button for the anime. If Candyplay can't find the selected entry, it hides the link. Room invitations take priority. Candyplay dims the paused image in the preview. On Discord, the play icon changes to a pause icon.

Turn on **Show an episode thumbnail** to replace the cover with an image from the episode. Candyplay looks up the series title on TVMaze. If there's no image, the cover stays in place. Only if you enable **Upload a frame if there's no image** will Candyplay send a video frame to a public host (x0.at, Litterbox, freeimage.host, imglink.cc or tempfile.org). Anyone with the link can view it. This option is off by default. If Discord can't show the thumbnail, the cover comes back. Movies always use their cover.

With **Hide spoilers** on, the thumbnail for a new episode appears once you're a fifth of the way through.

To hide your activity while sharing is on:

- Turn on **Hide activity when paused** in **Settings → Integrations** to hide the series while the video is paused. It reappears when you resume playback.
- Uncheck **More options → Show on Discord** in the player to hide it until you return to the library. Candyplay will still save your progress.

### Invite people to a room

1. Open Discord on your desktop. In Candyplay, go to **Settings → Integrations → Discord**, turn on **Show what I watch on Discord** and **Let others join my rooms from Discord**, then click **Save changes**.
2. Create a room in **Watch together**. Choose **With my approval** to decide who gets in. Discord receives the invitation, which people who see your activity can also use.
3. Open a Discord chat and click **+ → Invite to Play Candyplay**. You can do this before choosing an episode or during playback. Discord shows Candyplay as a game while invites are available.
4. When someone clicks **Join** in Discord, Candyplay opens on their PC. If they're already watching a video, the invite waits until they close the player. Everyone needs their own copy of the episode.

If the option is missing, click **Test connection** in Candyplay. Check that activity sharing is on in Discord and that the room is open and has space. If you use another client, an older version of Candyplay or a server with a very long address, you can also use **Copy code** in the room.

Episodes you watch with **Play without history** never appear on Discord.
