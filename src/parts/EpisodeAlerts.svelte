<script lang="ts">
  import { Bell, ChevronLeft, ChevronRight, X } from '@lucide/svelte'
  import { notifyEpisode } from '../commands/notifications'
  import { playOrLocate, playback } from '../commands/playback.svelte'
  import { nameOf, type Day } from '../discovery/anime'
  import { linkedCards } from '../discovery/links'
  import { load } from '../discovery/api'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { episodeAlert, following, sequelOf, latestReleases, releaseWindow } from '../lib/alerts'
  import { seasonIds } from '../lib/activity'
  import { place } from '../lib/format'
  import { t } from '../lib/i18n'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import { dialogs } from '../state/dialogs.svelte'

  function read(key: string): string[] {
    try {
      const seen = JSON.parse(localStorage.getItem(key) ?? '[]')
      return Array.isArray(seen) ? seen : []
    } catch {
      return []
    }
  }
  let dismissed = $state(read('dismissedEpisodes'))
  let seen = $state(read('episodeAlertsSeen'))
  function remember(list: string[], key: string, items: string[]) {
    list.push(...items)
    if (list.length > 500) list.splice(0, list.length - 500)
    try {
      localStorage.setItem(key, JSON.stringify(list))
    } catch {
      /* session only */
    }
  }
  let candidates = $derived.by(() => {
    if (!preferences.saved.episodeAlerts || library.sample) return []
    return library.visible.flatMap((series) => {
      const item = following(series, library.unavailable, library.seasonEnd)
      if (!item) return []
      const meta = artwork.of(item.anchor)
      const id = seasonIds(meta).anilist
      const complete =
        !item.local &&
        item.last === item.anchor &&
        !!id &&
        meta?.episodes === item.last.episode &&
        !series.items.some((m) => m.season > item.season)
      return [{ ...item, series, id, complete }]
    })
  })
  let owned = $derived.by(() => {
    const ids = new Set<number>()
    for (const s of library.series) {
      let season = -1
      for (const m of s.items) {
        if (m.season === season) continue
        season = m.season
        const id = seasonIds(artwork.of(m)).anilist
        if (id) ids.add(id)
      }
    }
    return ids
  })
  const idsOf = (ids: number[]) => [...new Set(ids)].sort((a, b) => a - b).join(',')
  let completed = $derived(idsOf(candidates.flatMap((c) => (c.complete && c.id ? [c.id] : []))))
  let hour = $derived(Math.floor(discovery.now / 3600000))
  const sequels = new Resource((signal) => {
    hour
    if (completed && preferences.saved.metadata)
      return linkedCards(completed.split(',').map(Number), signal, true)
  })
  let targets = $derived.by(() => {
    const finished = new Map(sequels.data?.map((c) => [c.id, c]))
    return candidates.flatMap((item) => {
      if (!item.id) return []
      const sequel = item.complete ? sequelOf(finished.get(item.id), item.last, owned) : undefined
      if (item.complete && !sequel) return []
      const id = sequel?.id ?? item.id
      return typeof id === 'number' ? [{ ...item, id, sequel }] : []
    })
  })
  let ids = $derived(idsOf(targets.map((t) => t.id)))
  const step = 15 * 60
  let interval = $derived(Math.floor(discovery.now / 1000 / step) * step)
  async function schedules(ids: string, start: number, signal: AbortSignal) {
    const all = ids.split(',').map(Number)
    const rows: Day['airingSchedules'] = []
    // Include the next refresh interval so a premiere can appear while Home stays open.
    for (let i = 0; i < all.length; i += 30) {
      const variables = { ids: all.slice(i, i + 30), from: start - releaseWindow, to: start + step }
      for (let page = 1; ; page++) {
        const { today } = await load('day', { ...variables, page }, signal)
        rows.push(...today.airingSchedules)
        if (!today.pageInfo.hasNextPage || !today.airingSchedules.length) break
      }
    }
    return rows
  }
  const feed = new Resource((signal) => {
    if (ids && preferences.saved.metadata) return schedules(ids, interval, signal)
  })
  let alerts = $derived.by(() => {
    const releases = latestReleases(feed.data ?? [], discovery.now)
    return targets.flatMap((item) => {
      const { sequel } = item
      const target = sequel ? { season: item.season + 1, episode: 1 } : item
      const kind = episodeAlert(target.episode, item.local, releases.get(item.id), item.last.played)
      const key = JSON.stringify([item.id, item.last.id, target.season, target.episode])
      if (!kind || dismissed.includes(key)) return []
      const label = sequel
        ? nameOf(sequel) + ' / ' + place(target)
        : item.series.title + ' / ' + place(item)
      return [{ ...item, key, kind, label, sequel, text: t(`alerts.${kind}`) }]
    })
  })
  let index = $state(0)
  let alert = $derived(alerts[index] ?? alerts[0])
  $effect(() => {
    if (playback.active || notices.busy || notices.text || dialogs.element?.open || library.starting)
      return
    const fresh = alerts.filter((a) => !seen.includes(a.key))
    if (!fresh.length) return
    remember(
      seen,
      'episodeAlertsSeen',
      fresh.map((a) => a.key),
    )
    const title = fresh.length > 1 ? t('settings.library.alerts') : fresh[0].label
    const body = fresh.length > 1 ? t('alerts.new', { n: fresh.length }) : fresh[0].text
    const fallback = () => {
      if (router.page !== 'home') notices.show(fresh.length > 1 ? body : title + ' — ' + body)
    }
    if (preferences.saved.windowsAlerts) {
      void notifyEpisode(title, body).then((sent) => {
        if (!sent) fallback()
      })
    } else fallback()
  })
</script>

{#if router.page === 'home' && alert}
  <section aria-label={t('settings.library.alerts')} aria-live="polite">
    <Bell size={18} />
    <button
      class="notice"
      onclick={() => {
        if (alert.local) playOrLocate(alert.local)
        else if (alert.sequel) dialogs.show('anime', { anime: alert.sequel })
        else router.open(alert.series, alert.anchor)
      }}
    >
      <strong>{alert.label}</strong><span>{alert.text}</span>
    </button>
    {#if alerts.length > 1}
      <button
        class="icon"
        aria-label={t('alerts.previous')}
        onclick={() => (index = (alerts.indexOf(alert) + alerts.length - 1) % alerts.length)}
        ><ChevronLeft /></button
      >
      <small>{alerts.indexOf(alert) + 1} / {alerts.length}</small>
      <button
        class="icon"
        aria-label={t('alerts.next')}
        onclick={() => (index = (alerts.indexOf(alert) + 1) % alerts.length)}><ChevronRight /></button
      >
    {/if}
    <button
      class="icon"
      aria-label={t('app.dismiss')}
      onclick={() => {
        remember(dismissed, 'dismissedEpisodes', [alert.key])
        index = 0
      }}><X /></button
    >
  </section>
{/if}

<style>
  section {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.7rem 0.5rem 1rem;
    margin-bottom: 1rem;
    border-radius: 0.8rem;
    background: var(--control);
    color: var(--accent);
  }
  section :global(svg),
  small {
    flex: none;
  }
  small {
    color: var(--secondary);
  }
  .notice {
    flex: 1;
    min-width: 0;
    justify-content: start;
    flex-wrap: wrap;
    gap: 0.28rem 1rem;
    text-align: left;
  }
  strong {
    font-weight: 600;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  span {
    font-size: 0.93rem;
  }
  .notice:hover strong {
    color: var(--accent);
  }
</style>
