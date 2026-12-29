# MyAnimeList, AniList and Discord

[Back to the README](../../README.md) &emsp; [Español](../es/integrations.md)

## MyAnimeList and AniList

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the app. You can connect both accounts.

Candyplay updates each connected list when you finish a new episode. If the service knows the episode count, Candyplay marks the series as completed when you finish the last one.

### What gets synced

If you skip episode 6 and finish episode 7, your list will show 7 episodes watched. If you've already reached episode 8, your progress will stay at 8.

Candyplay doesn't import your list or upload your existing watch history. Rewatching an episode or marking it as watched manually won't change your list.

If you watch offline, Candyplay tries again when you're back online. Each account has its own pending updates.

### If a season isn't updating

In **Settings → Integrations**, select the pending season and choose the correct AniList entry. Check that your episode numbers match the ones the service uses for that season.

Candyplay skips season 0 specials, unidentified videos and seasons set to **Local files only**.

If AniList access expires, choose **Renew access** and authorize the same account again to keep your pending updates.

### Disconnect an account

**Disconnect** deletes the access saved on your PC and discards that account's pending updates. Your list stays as it is. To revoke access on AniList or MyAnimeList too, remove Candyplay in that account's settings.

## Discord Rich Presence

Sharing is off by default. To turn it on, allow activity sharing in the Discord desktop app. In Candyplay, enable **Settings → Integrations → Show what I watch on Discord** and save your changes.

Your profile shows `S2E5: Episode title` under the series name. If you turn on **Hide spoilers** or the episode has no title, you'll see just `S2E5`. Videos without a match on AniList or TMDB appear as "Watching a video".

To hide your activity while sharing is on:

- Turn on **Hide activity when paused** in **Settings → Integrations** to hide the series while the video is paused. It reappears when you resume playback.
- Uncheck **More options → Show on Discord** in the player to hide it until you return to the library. Candyplay will still save your progress.

Episodes you watch with **Play without history** never appear on Discord.
