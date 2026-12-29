# MyAnimeList, AniList and Discord

[Back to the README](../../README.md) &emsp; [Español](../es/integrations.md)

## MyAnimeList and AniList

In **Settings → Integrations → Sync progress**, choose **Sign in with MyAnimeList** or **Sign in with AniList**. Authorize Candyplay in your browser and return to the app. You can connect both accounts.

By default, Candyplay updates your lists when you reach 80% of a new episode, even if you skipped ahead. Set **Video progress** to a value between 10% and 100%. Choose **Save** to apply it to future playback. Pending updates keep the percentage you used when you watched the episode.

Your library marks the episode as watched when it ends. If you close it earlier, you can resume where you left off.

### Change status, progress and score

Open an anime in **Explore** or **Calendar**, or select a season in **Library**. Choose **My lists** to check the status and episode count on each connected account.

Choose **Plan to watch**, **Watching**, **Paused**, **Dropped**, **Completed** or **Rewatching**. Select **Save** in the row for the account you want to update. If you see **Not on list**, saving a status adds the anime to that account. Saving **Completed** also marks every episode as watched on that account if the service knows the episode count. Manual changes leave your local history and **Plan to watch** list untouched.

If a season shows **No matching entry**, choose **Series info and artwork** and select the correct AniList entry. Some AniList entries have no MyAnimeList equivalent.

Use **Episodes watched** to raise or lower the count. If you reduce it on a completed series with a known episode count, the status changes to **Watching**. You can choose another status before saving.

**Your score** uses each account's rating scale. To clear it, select **No score** or erase the number. If the final episode completes an unrated series on your list, select **Rate** in the notification when you return to Candyplay.

Saving requires an internet connection. If the entry changes while you edit, select **Retry** to reload it before editing again.

### Undo an automatic update

Select **Undo** in the notification or in **My lists**. You can also review the last update for each account in **Settings → Integrations**. Confirm on the account you want to change. If the anime was already on your list, Candyplay restores the previous status and progress. If Candyplay just added it, you'll see **Remove from list** instead. Your local history stays the same.

While Candyplay is open, it remembers the last automatic update for up to 20 anime per account. Undo becomes unavailable if you change the entry, disconnect the account or close Candyplay.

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
