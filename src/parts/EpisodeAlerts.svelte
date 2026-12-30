<script lang="ts">
  import { Bell, ChevronLeft, ChevronRight, X } from '@lucide/svelte'
  import { playOrLocate, playback } from '../commands/playback.svelte'
  import { countdown, nameOf } from '../discovery/anime'
  import { load } from '../discovery/api'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { episodeAlert, following, sequelOf, type AlertCard } from '../lib/alerts'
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
      const item = following(
        series,
        library.unavailable,
        (m) => library.totalOf(m.title, m.season) || artwork.of(m)?.episodes,
      )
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
  const idsFor = (complete: boolean) =>
    [
      ...new Set(candidates.flatMap((c) => (!c.local && c.id && c.complete === complete ? [c.id] : []))),
    ].join(',')
  let ids = $derived(idsFor(false))
  let completed = $derived(idsFor(true))
  let interval = $derived(Math.floor(discovery.now / 900000))
  async function fetchCards(ids: string, signal: AbortSignal, withSequels = false) {
    const all = ids.split(',').map(Number)
    const result: AlertCard[] = []
    const batch = withSequels ? 10 : 30
    for (let i = 0; i < all.length; i += batch) {
      const data = await load('browse', { ids: all.slice(i, i + batch), page: 1, withSequels }, signal)
      result.push(...data.Page.media)
    }
    return result
  }
  const feed = new Resource((signal) => {
    interval
    if (ids && preferences.saved.metadata) return fetchCards(ids, signal)
  })
  // Separate queries so a failed sequel lookup can't suppress regular airing alerts.
  let hour = $derived(Math.floor(discovery.now / 3600000))
  const sequels = new Resource((signal) => {
    hour
    if (completed && preferences.saved.metadata) return fetchCards(completed, signal, true)
  })
  let alerts = $derived.by(() => {
    const cards = new Map(feed.data?.map((c) => [c.id, c]))
    const finished = new Map(sequels.data?.map((c) => [c.id, c]))
    return candidates.flatMap((item) => {
      const sequel =
        item.complete && item.id ? sequelOf(finished.get(item.id), item.last, owned) : undefined
      const card = sequel ?? (item.id ? cards.get(item.id) : undefined)
      const target = sequel ? { season: item.season + 1, episode: 1 } : item
      const kind = episodeAlert(target.episode, item.local, card, discovery.now)
      const key = JSON.stringify([
        sequel?.id ?? item.id,
        item.last.id,
        target.season,
        target.episode,
        kind,
      ])
      if (!kind || dismissed.includes(key)) return []
      const when =
        kind === 'soon' && card?.nextAiringEpisode
          ? countdown(card.nextAiringEpisode.airingAt, discovery.now).toLowerCase()
          : ''
      const label = sequel
        ? nameOf(sequel) + ' / ' + place(target)
        : item.series.title + ' / ' + place(item)
      return [{ ...item, key, kind, label, sequel, text: t(`alerts.${kind}`, { when }) }]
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
    if (router.page !== 'home')
      notices.show(
        fresh.length > 1 ? t('alerts.new', { n: fresh.length }) : fresh[0].label + ' — ' + fresh[0].text,
      )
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
