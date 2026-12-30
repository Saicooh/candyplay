<script lang="ts">
  import { Bell, ChevronLeft, ChevronRight, X } from '@lucide/svelte'
  import { playOrLocate, playback } from '../commands/playback.svelte'
  import { countdown, type Card } from '../discovery/anime'
  import { load } from '../discovery/api'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { episodeAlert, following } from '../lib/alerts'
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
      const item = following(series, library.unavailable)
      if (!item) return []
      const meta = artwork.of(item.last)
      if (!item.local && meta?.episodes && item.episode > meta.episodes) return []
      return [{ ...item, series, id: meta?.linkedId }]
    })
  })
  let ids = $derived([...new Set(candidates.flatMap((c) => (!c.local && c.id ? [c.id] : [])))].join(','))
  let interval = $derived(Math.floor(discovery.now / 900000))
  const feed = new Resource((signal) => {
    interval
    if (!ids || !preferences.saved.metadata) return
    const all = ids.split(',').map(Number)
    return (async () => {
      const result: Card[] = []
      for (let i = 0; i < all.length; i += 30) {
        const data = await load('browse', { ids: all.slice(i, i + 30), page: 1 }, signal)
        result.push(...data.Page.media)
      }
      return result
    })()
  })
  let alerts = $derived.by(() => {
    const cards = new Map(feed.data?.map((c) => [c.id, c]))
    return candidates.flatMap((item) => {
      const card = item.id ? cards.get(item.id) : undefined
      const kind = episodeAlert(item.episode, item.local, card, discovery.now)
      const key = JSON.stringify([item.id, item.last.id, item.last.season, item.episode, kind])
      if (!kind || dismissed.includes(key)) return []
      const when =
        kind === 'soon' && card?.nextAiringEpisode
          ? countdown(card.nextAiringEpisode.airingAt, discovery.now).toLowerCase()
          : ''
      const label =
        item.series.title + ' / ' + place({ season: item.last.season, episode: item.episode })
      return [{ ...item, key, kind, label, text: t(`alerts.${kind}`, { when }) }]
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
      onclick={() => (alert.local ? playOrLocate(alert.local) : router.open(alert.series))}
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
