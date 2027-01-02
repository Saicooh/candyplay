<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Component } from 'svelte'
  import { interrupted } from '../commands/playback.svelte'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { edition } from '../lib/news'
  import { dialogs, type DialogName } from '../state/dialogs.svelte'
  import AddFolder from './AddFolder.svelte'
  import Anime from './Anime.svelte'
  import Activity from './Activity.svelte'
  import Roulette from './Roulette.svelte'
  import Copies from './Copies.svelte'
  import Details from './Details.svelte'
  import News from './News.svelte'
  import MatchAnime from './MatchAnime.svelte'
  import EditEpisode from './EditEpisode.svelte'
  import FindMarks from './FindMarks.svelte'
  import ForgetFolder from './ForgetFolder.svelte'
  import Guide from './Guide.svelte'
  import InstallUpdate from './InstallUpdate.svelte'
  import Interrupted from './Interrupted.svelte'
  import LocateEpisode from './LocateEpisode.svelte'
  import Measure from './Measure.svelte'
  import MergeLists from './MergeLists.svelte'
  import SyncHistory from './SyncHistory.svelte'
  import EpisodeTag from './EpisodeTag.svelte'
  import SeasonParts from './SeasonParts.svelte'
  import OfflineFolder from './OfflineFolder.svelte'
  import OtherVersion from './OtherVersion.svelte'
  import LibraryTools from './LibraryTools.svelte'
  import Sequels from './Sequels.svelte'
  import Queue from './Queue.svelte'
  import RemoveEpisode from './RemoveEpisode.svelte'
  import RenameSeries from './RenameSeries.svelte'
  import Report from './Report.svelte'
  import RestoreHistory from './RestoreHistory.svelte'
  import Room from './Room.svelte'
  import SampleEpisode from './SampleEpisode.svelte'
  import SaveSettings from './SaveSettings.svelte'
  import Shelves from './Shelves.svelte'
  import WatchOrder from './WatchOrder.svelte'
  import SeasonTotal from './SeasonTotal.svelte'
  import Tracks from './Tracks.svelte'
  import Versions from './Versions.svelte'
  import Watched from './Watched.svelte'
  const views: Record<DialogName, Component> = {
    shelves: Shelves,
    route: WatchOrder,
    guide: Guide,
    news: News,
    anime: Anime,
    activity: Activity,
    merge: MergeLists,
    syncHistory: SyncHistory,
    episodeTag: EpisodeTag,
    parts: SeasonParts,
    roulette: Roulette,
    forgetFolder: ForgetFolder,
    saveSettings: SaveSettings,
    addFolder: AddFolder,
    sample: SampleEpisode,
    tracks: Tracks,
    details: Details,
    match: MatchAnime,
    interrupted: Interrupted,
    offline: OfflineFolder,
    edit: EditEpisode,
    locate: LocateEpisode,
    remove: RemoveEpisode,
    versions: Versions,
    rename: RenameSeries,
    seasonTotal: SeasonTotal,
    gaps: LibraryTools,
    extras: LibraryTools,
    sequels: Sequels,
    queue: Queue,
    copies: Copies,
    restore: RestoreHistory,
    report: Report,
    marks: FindMarks,
    otherVersion: OtherVersion,
    measure: Measure,
    update: InstallUpdate,
    watched: Watched,
    roomAlone: Room,
    roomChange: Room,
    roomEnd: Room,
    roomHost: Room,
    roomKick: Room,
  }

  const located: DialogName[] = [
    'tracks',
    'locate',
    'edit',
    'remove',
    'versions',
    'otherVersion',
    'watched',
    'episodeTag',
  ]
  let { name, media, pendingNews } = $derived(dialogs)
  let View = $derived(name && views[name])
  let title = $derived(
    name === 'news' && !pendingNews
      ? t('dialogs.news.history')
      : pendingNews && pendingNews.length > 1
        ? t('dialogs.news.range', { from: pendingNews.at(-1)!.version, to: edition })
        : name && t(`dialogs.${name}.title`, { version: edition, name: dialogs.person?.name ?? '' }),
  )
</script>

<dialog
  bind:this={dialogs.element}
  onclose={async () => {
    dialogs.shown = dialogs.element.open
    // Keep the content while the dialog fades out.
    await Promise.allSettled(dialogs.element.getAnimations().map((a) => a.finished))
    if (
      !dialogs.element.open &&
      (dialogs.name === 'shelves' ||
        dialogs.name === 'route' ||
        dialogs.name === 'guide' ||
        dialogs.name === 'news' ||
        dialogs.name === 'anime' ||
        dialogs.name === 'activity' ||
        dialogs.name === 'merge' ||
        dialogs.name === 'syncHistory' ||
        dialogs.name === 'gaps' ||
        dialogs.name === 'extras' ||
        dialogs.name === 'sequels' ||
        dialogs.name === 'episodeTag' ||
        dialogs.name === 'parts' ||
        dialogs.name === 'roulette')
    )
      dialogs.name = undefined
  }}
  aria-label={title}
  class={{
    activity: name === 'activity',
    merge: name === 'merge' || name === 'syncHistory',
    large:
      name === 'shelves' ||
      name === 'route' ||
      name === 'tracks' ||
      name === 'match' ||
      name === 'extras' ||
      name === 'gaps' ||
      name === 'queue',
    anime: name === 'anime',
    guide: name === 'guide',
    news: name === 'news',
    picture: name === 'details' || name === 'anime',
  }}
>
  {#if name && name !== 'details' && name !== 'anime'}
    <div class="dialog-title">
      <h2>
        {name === 'interrupted' ? t('dialogs.interrupted.at', { time: clock(interrupted.at) }) : title}
      </h2>
      <button aria-label={t('dialogs.close')} class="icon" onclick={dialogs.close}><X /></button>
    </div>
    {#if media && !media.unsure && located.includes(name)}
      <p class="crumbs">
        {media.title}{media.season ? ' / ' + seasonName(media.season) : ''} / {episodeName(media)}
      </p>
    {/if}
  {/if}
  {#key dialogs.turn}<View />{/key}
</dialog>
