<script lang="ts">
  import {
    ArrowUp,
    ArrowDown,
    Check,
    Play,
    Plus,
    Search,
    X,
    CalendarDays,
    Settings2,
  } from '@lucide/svelte'
  import { onDestroy, onMount } from 'svelte'
  import { play } from '../commands/playback.svelte'
  import { readRoute, saveRoute } from '../commands/shelves'
  import { linkedCards } from '../discovery/links'
  import { discovery } from '../discovery/state.svelte'
  import { formatLabel } from '../lib/artwork'
  import { locale, t } from '../lib/i18n'
  import {
    localParts,
    partProgress,
    relatedParts,
    routeParts,
    seriesKey,
    type Route,
  } from '../lib/shelves'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { notices } from '../state/notices.svelte'
  import Artwork from '../parts/Artwork.svelte'
  const media = dialogs.media!
  const origin = seriesKey(media)
  let route = $state.raw<Route>({
    added: [],
    omitted: [],
    order: [],
    remote: [],
    chronology: [],
    mode: 'air',
  })
  // Until the saved order arrives, a change would replace it.
  let ready = $state(false)
  onMount(async () => {
    try {
      route = await readRoute(origin)
      ready = true
    } catch (e) {
      notices.fail(e)
    }
  })
  let local = $derived(localParts(library.visible, artwork.of))
  let parts = $derived(
    routeParts(local, origin, route).filter(
      (p) => !library.isHidden(p.title) && (!p.anime || !discovery.hidden.has(p.anime)),
    ),
  )
  let rows = $derived(
    parts.map((p) => {
      const m = p.items[0]
      const total = m?.season
        ? library.totalOf(m.title, m.season) || p.total || p.items.length
        : p.total || p.items.length
      return partProgress(p, total, library.unavailable)
    }),
  )
  let next = $derived(rows.find((r) => !r.finished))
  let options = $derived(local.filter((p) => !parts.some((x) => x.key === p.key)))
  let adding = $state(false)
  let editing = $state(false)
  let picked = $state('')
  let busy = $state(false)
  let ids = $derived(parts.flatMap((p) => (p.anime && p.items.length ? [p.anime] : [])))
  const abort = new AbortController()
  onDestroy(() => abort.abort())
  async function save(change: Partial<Route>) {
    const before = route
    const next = { ...route, ...change }
    // Show it right away, so a second click starts from this order.
    route = next
    try {
      await saveRoute(origin, next)
    } catch (e) {
      if (route === next) route = before
      notices.fail(e)
    }
  }
  function move(i: number, d: number) {
    const order = parts.map((p) => p.key)
    ;[order[i], order[i + d]] = [order[i + d], order[i]]
    save({ order, mode: 'custom' })
  }
  function add() {
    if (!picked) return
    save({
      added: [...new Set([...route.added, picked])],
      omitted: route.omitted.filter((k) => k !== picked),
    })
    picked = ''
    adding = false
  }
  async function find() {
    busy = true
    try {
      const cards = await linkedCards(ids, abort.signal, true)
      if (!abort.signal.aborted)
        save({
          remote: relatedParts(cards),
          omitted: route.omitted.filter((k) => !k.startsWith('anime:')),
        })
    } catch (e) {
      if (!abort.signal.aborted) notices.fail(e)
    } finally {
      busy = false
    }
  }
  function date(value: number) {
    const y = Math.floor(value / 10000),
      month = Math.floor(value / 100) % 100,
      day = value % 100
    return month
      ? new Date(y, month - 1, day || 1).toLocaleDateString(locale, {
          year: 'numeric',
          month: 'short',
          day: day ? 'numeric' : undefined,
        })
      : String(y)
  }
</script>

{#if ready}
  <div class="toolbar">
    <CalendarDays />
    <select
      aria-label={t('route.order')}
      value={route.mode}
      onchange={(e) => save({ mode: e.currentTarget.value as Route['mode'] })}
    >
      <option value="air">{t('route.air')}</option>
      {#if route.order.length}<option value="custom">{t('route.manual')}</option>{/if}
      {#if route.chronology.length}<option value="story">{t('route.story')}</option>{/if}
    </select>
    <button class="btn plain" aria-pressed={editing} onclick={() => (editing = !editing)}
      ><Settings2 />{editing ? t('route.done') : t('route.edit')}</button
    >
  </div>
  {#if editing}
    <p>{t('route.manualHint')}</p>
    {#if route.mode === 'custom'}<button
        class="btn"
        onclick={() => save({ chronology: parts.map((p) => p.key), mode: 'story' })}
        >{t('route.confirmStory')}</button
      >{/if}
  {/if}
  {#if !editing && route.mode === 'air' && parts.some((p) => !p.date)}
    <small>{t('route.undated')}</small>
  {/if}
  <div class="watch-parts">
    {#each rows as { p, current, done, total, missing, single, finished, playable }, i (p.key)}
      <article class={{ next: p === next?.p, finished }}>
        <span class="dot"
          >{#if finished}<Check size={16} />{:else}{i + 1}{/if}</span
        >
        {#if current}<span class="poster"><Artwork item={current} /></span>{/if}
        <div class="copy">
          <b>{p.title}</b>
          <small
            >{[
              p.date ? date(p.date) : '',
              formatLabel(p.format),
              current ? done + ' / ' + total : t('route.absent'),
              single
                ? t('gap.episode', { n: single })
                : current && missing
                  ? t('route.missing', { n: missing })
                  : '',
            ]
              .filter(Boolean)
              .join(' · ')}</small
          >
        </div>
        {#if editing}
          <button class="icon" disabled={i === 0} aria-label={t('route.up')} onclick={() => move(i, -1)}
            ><ArrowUp /></button
          >
          <button
            class="icon"
            disabled={i === parts.length - 1}
            aria-label={t('route.down')}
            onclick={() => move(i, 1)}><ArrowDown /></button
          >
          {#if !p.key.startsWith(origin + '/')}<button
              class="icon"
              aria-label={t('route.unlink')}
              onclick={() => save({ omitted: [...route.omitted, p.key] })}><X /></button
            >{/if}
        {:else if p === next?.p}
          <button class="btn primary" disabled={!playable} onclick={() => play(current)}
            ><Play />{t('route.next')}</button
          >
        {:else if playable}
          <button
            class="icon"
            aria-label={t('route.play', { name: p.title })}
            onclick={() => play(current, { restart: finished })}><Play /></button
          >
        {/if}
      </article>
    {:else}<p>{t('shelf.none')}</p>{/each}
  </div>
  {#if adding}
    <div class="toolbar">
      <select bind:value={picked} aria-label={t('route.add')}>
        <option value="">{t('route.add')}</option>
        {#each options as p}<option value={p.key}>{p.title}</option>{/each}
      </select>
      <button class="btn primary" disabled={!picked} onclick={add}><Plus />{t('route.link')}</button>
      <button class="icon" aria-label={t('shelf.cancel')} onclick={() => (adding = false)}><X /></button>
    </div>
  {:else}
    <div class="actions">
      {#if options.length}<button class="btn" onclick={() => (adding = true)}
          ><Plus />{t('route.add')}</button
        >{/if}
      {#if ids.length && preferences.saved.metadata}
        <button class="btn plain" disabled={busy} onclick={find}
          ><Search />{busy ? t('one.checking') : t('route.find')}</button
        >
      {/if}
    </div>
  {/if}
{/if}

<style>
  .toolbar,
  article {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }
  .toolbar {
    color: var(--secondary);
    margin-bottom: 0.7rem;
  }
  select {
    min-width: 0;
    max-width: 100%;
    margin-right: auto;
    flex-shrink: 1;
  }
  .watch-parts {
    margin: 1rem 0;
  }
  article {
    border-radius: 0.9rem;
    padding: 0.8rem 0.85rem;
    gap: 0.8rem;
  }
  .copy {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .dot {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    flex: none;
    color: var(--muted);
    border-radius: 50%;
    background: var(--control);
    font-weight: 600;
  }
  .poster {
    width: 3.4rem;
    flex: none;
  }
  .next {
    background: var(--active);
  }
  .next .dot {
    color: var(--accent);
    border: 1px solid currentColor;
  }
  .finished .dot {
    color: var(--info);
    background: color-mix(in srgb, var(--info) 14%, transparent);
  }
  small {
    display: block;
    color: var(--secondary);
    margin-top: 0.3rem;
  }
  .actions {
    flex-wrap: wrap;
    justify-content: start;
  }
  p {
    margin: 0.7rem 0;
  }
</style>
