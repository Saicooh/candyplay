# MyAnimeList, AniList and Discord

[Back to the README](../../README.md) &emsp; [Español](../es/integrations.md)

## MyAnimeList and AniList

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the app. You can connect both accounts.

Candyplay updates each connected list when you reach 80% of a new episode, even if you skipped ahead. If the service knows the episode count, the series is marked as completed when you reach that point in the last one.

Your library marks the episode as watched when it ends. If you close it earlier, you can resume where you left off.

### Choose what to watch

**My lists** opens on **Watching**. Search for a series, select an account or switch between list and grid views. If both accounts have the same series, you can compare their progress. The main play button resumes from your local history. If either account points to a different episode and you have the file, you can play it from that account's row.

In **Explore** and **Calendar**, **On my lists** matches either account. Filters apply to the current results page or day. In the calendar, **On my PC** checks that you can play that exact episode of that season.

Open **Surprise me** from **Library** or **My lists**. Choose planned series, series you're watching or both, then spin the wheel. Each round includes up to eight series with playable files. Planned series need the first episode. You can spin again or play the result.

### Edit an anime

Right-click a cover in **My lists**, **Explore** or **Calendar**. In **Library**, open the series menu and choose **My lists**. Select **+1** to add an episode or enter the total you've watched. Rate the anime using each account's scoring scale. Open **More options** to edit dates, rewatch count and notes.

Choose **Plan to watch**, **Watching**, **Paused**, **Dropped**, **Completed** or **Rewatching**. Select **Save** in the row for the account you want to update. If you see **Not on list**, saving a status adds the anime to that account. Saving **Completed** also marks every episode as watched on that account if the service knows the episode count. Manual changes leave your local history and **Plan to watch** list untouched.

If a season shows **No matching entry**, choose **Series info and artwork** and select the correct AniList entry. Some AniList entries have no MyAnimeList equivalent.

Saving requires an internet connection. If the entry changes while you edit, select **Retry** to reload it before editing again.

### When you finish a series

If syncing completes an unrated series, you can select **Rate** or dismiss the prompt when you return from the player. **What to watch next** opens the anime page with sequels and recommendations from AniList. You can save a series you don't have yet to **Plan to watch**.

Under **My lists → Statistics**, local playback time counts from this update and excludes pauses, buffering and private playback. Each account shows a separate estimate based on known episode lengths and watch counts.

### What gets synced automatically

If you skip episode 6 and watch episode 7, your list will show 7 episodes watched. If you've already reached episode 8, your progress will stay at 8.

Candyplay fetches your lists when you open them or filter by them and keeps them in memory. Your existing watch history stays on your PC. Rewatching an episode or marking it as watched manually in your library won't change your lists.

If you watch offline, Candyplay tries again when you're back online. Each account has its own pending updates.

### If a season isn't updating

In **Settings → Integrations**, select the pending season and choose the correct AniList entry. Check that your episode numbers match the ones the service uses for that season.

Candyplay skips season 0 specials, unidentified videos and seasons set to **Local files only**.

If access expires, choose **Renew access** in **Settings → Integrations** and authorize the same account again to keep your pending updates.

### Disconnect an account

**Disconnect** deletes the access saved on your PC and discards that account's pending updates. Your list stays as it is. To revoke access on AniList or MyAnimeList too, remove Candyplay in that account's settings.

## Discord Rich Presence

Sharing is off by default. To turn it on, allow activity sharing in the Discord desktop app. In Candyplay, enable **Settings → Integrations → Show what I watch on Discord** and save your changes.

Your profile shows `S2E5: Episode title` under the series name. If you turn on **Hide spoilers** or the episode has no title, you'll see just `S2E5`. Videos without a match on AniList or TMDB appear as "Watching a video".

To hide your activity while sharing is on:

- Turn on **Hide activity when paused** in **Settings → Integrations** to hide the series while the video is paused. It reappears when you resume playback.
- Uncheck **More options → Show on Discord** in the player to hide it until you return to the library. Candyplay will still save your progress.

Episodes you watch with **Play without history** never appear on Discord.
