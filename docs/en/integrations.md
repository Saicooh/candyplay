# MyAnimeList, AniList and Discord

[Back to the README](../../README.md) &emsp; [Español](../es/integrations.md)

## MyAnimeList and AniList

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the app. You can connect both accounts.

Candyplay updates each connected list when you reach 80% of a new episode, even if you skipped ahead. If the service knows the episode count, the series is marked as completed when you reach that point in the last one.

Your library marks the episode as watched when it ends. If you close it earlier, you can resume where you left off.

### View and change the status of an anime

Open an anime in **Explore** or **Calendar**, or select a season in **Library**. Choose **My lists** to check the status and episode count on each connected account.

Choose **Plan to watch**, **Watching**, **Paused**, **Dropped**, **Completed** or **Rewatching**. Select **Save** in the row for the account you want to update. If you see **Not on list**, saving a status adds the anime to that account. Saving **Completed** also marks every episode as watched on that account if the service knows the episode count. Manual changes leave your local history and **Plan to watch** list untouched.

If a season shows **No matching entry**, choose **Series info and artwork** and select the correct AniList entry. Some AniList entries have no MyAnimeList equivalent.

Status changes require an internet connection. If your progress or status changes while you edit, select **Retry** to reload the current entry and choose your status again.

### What gets synced automatically

If you skip episode 6 and watch episode 7, your list will show 7 episodes watched. If you've already reached episode 8, your progress will stay at 8.

Candyplay doesn't import your list or upload your existing watch history. Rewatching an episode or marking it as watched manually won't change your list.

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
