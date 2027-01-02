<script lang="ts">
  import { ArrowLeft, Check, Plus, Search, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { play } from '../commands/playback.svelte'
  import { description, episodeName, progress, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { describe, MAX_QUEUE, sameEpisode } from '../lib/rooms'
  import { started } from '../lib/series'
  import { key } from '../lib/titles'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import Still from '../parts/Still.svelte'
  import Segments from '../settings/Segments.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'

  /** Goes back to the episode that the room already has. */
  let { done, queuing }: { done?: () => void; queuing: boolean } = $props()
  let queue = $derived(room.view?.queue ?? [])
  let full = $derived(queue.length >= MAX_QUEUE)
  let query = $state('')
  let title = $state('')
  let season = $state(0)
  let list: HTMLElement | undefined = $state()

  const order = ['watching', 'pending', 'paused', 'finished']
  let shown = $derived.by(() => {
    const q = key(query)
    const found = q ? library.titles.matching(q) : library.series
    const visible = found.filter((s) => !library.isHidden(s.title))
    return visible.sort((a, b) => order.indexOf(a.status) - order.indexOf(b.status))
  })
  let series = $derived(title ? library.series.find((s) => s.title === title) : undefined)
  let seasons = $derived([...new Set(series?.items.map((m) => m.season))])
  let episodes = $derived(series?.items.filter((m) => m.season === season) ?? [])

  async function choose(s: (typeof shown)[number]) {
    title = s.title
    season = s.current.season
    await tick()
    const now = list?.querySelector<HTMLElement>('.now') ?? list?.querySelector('button')
    now?.focus({ preventScroll: true })
    if (now && now.offsetTop > innerHeight * 0.7) now.scrollIntoView({ block: 'center' })
    else router.body.scrollTop = 0
  }
  function back() {
    const from = title
    title = ''
    void tick().then(() =>
      list?.querySelector<HTMLElement>(`[data-title="${CSS.escape(from)}"]`)?.focus(),
    )
  }
  function put(m: Media) {
    if (queuing) return void room.send({ type: 'enqueue', episode: describe(m, room.shelf) })
    done?.()
    void play(m)
  }
  const nameOf = (m: Media) => (!router.hidden(m) && artwork.detail(m)?.title) || ''
</script>

<section aria-label={t('room.pick.title')}>
  <div class="top">
    {#if series}
      <button class="icon" aria-label={t('room.pick.back')} title={t('room.pick.back')} onclick={back}
        ><ArrowLeft /></button
      >
      <div class="titles">
        <h2 title={series.title}>{series.title}</h2>
        <p>{t(queuing ? 'room.queue.pick' : 'room.pick.episode')}</p>
      </div>
      {#if seasons.length > 1}
        <div class="seasons">
          <Segments
            label={t('fields.season')}
            options={seasons.map((n): [number, string] => [n, seasonName(n)])}
            bind:value={season}
          />
        </div>
      {/if}
    {:else}
      <div class="titles">
        <h2>{t(queuing ? 'room.queue.add' : done ? 'room.change' : 'room.pick.title')}</h2>
        <p>{t('room.pick.series')}</p>
      </div>
      <div class="finder">
        <Search size={18} />
        <input
          aria-label={t('room.pick.search')}
          placeholder={t('room.pick.search')}
          autocomplete="off"
          spellcheck="false"
          bind:value={query}
        />
        {#if query}<button aria-label={t('header.clearSearch')} onclick={() => (query = '')}
            ><X size={18} /></button
          >{/if}
      </div>
    {/if}
    {#if done && !queuing}<button class="btn" onclick={done}>{t('common.cancel')}</button>{/if}
  </div>
  {#if queuing && full}<p role="status">{t('room.refused.queueFull')}</p>{/if}
  {#if series}
    <div class="episodes" bind:this={list}>
      {#each episodes as m (m.id)}
        {const info = $derived(queuing && describe(m, room.shelf))}
        {const added = $derived(info && queue.some((item) => sameEpisode(item.episode, info)))}
        <button
          class={['episode', { now: queuing ? added : m === series.current, watched: m.watched, added }]}
          disabled={library.unavailable(m) || added || (queuing && full)}
          onclick={() => put(m)}
        >
          <span class="still">
            <Still {m} hidden={router.hidden(m)} />
            {#if queuing}
              <span class="mark"
                >{#if added}<Check size={17} />{:else}<Plus size={17} />{/if}</span
              >
            {/if}
            {#if started(m) && !m.watched && m.position}
              <span class="bar"><i style:width={progress(m) + '%'}></i></span>
            {/if}
          </span>
          <b>{episodeName(m)}</b>
          <small
            >{#if library.unavailable(m)}{t(library.offline(m) ? 'episode.offline' : 'episode.missing')}
            {:else if added}<em>{t('room.queue.added')}</em>
            {:else if m === series.current && series.status !== 'finished'}<em>{t('room.pick.next')}</em
              >{nameOf(m) && ' · ' + nameOf(m)}
            {:else}{nameOf(m) || (m.watched ? t('episode.watched') : '')}{/if}</small
          >
        </button>
      {/each}
    </div>
  {:else}
    <div class="series" bind:this={list}>
      {#each shown as s (s.title)}
        <button data-title={s.title} onclick={() => choose(s)}>
          <span class="poster"><Artwork item={s.current} /></span>
          <b title={s.title}>{s.title}</b>
          <small>{description(s)[0]}</small>
        </button>
      {:else}
        <p class="none">{t('room.pick.none')}</p>
      {/each}
    </div>
  {/if}
</section>

<style>
  .top {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    margin-bottom: 1.2rem;
  }
  .titles {
    flex: 1 1 14rem;
    min-width: 0;
  }
  h2 {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .finder {
    flex: 0 1 20rem;
    height: 2.65rem;
  }
  .finder input {
    user-select: text;
  }
  .top > .btn {
    min-height: 2.65rem;
  }
  .seasons {
    max-width: 55%;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .seasons :global(button) {
    min-height: 2.5rem;
    padding-inline: 0.9rem;
    white-space: nowrap;
  }
  .series,
  .episodes {
    display: grid;
    gap: 1.3rem var(--gap);
    padding-bottom: 1.5rem;
  }
  .series {
    grid-template-columns: repeat(auto-fill, minmax(8.6rem, 1fr));
  }
  .episodes {
    grid-template-columns: repeat(auto-fill, minmax(12.5rem, 1fr));
    gap: 0.6rem;
  }
  :is(.series, .episodes) > button {
    display: block;
    min-width: 0;
    text-align: left;
    content-visibility: auto;
    contain-intrinsic-size: auto 13rem;
  }
  .poster,
  .still {
    display: block;
    margin-bottom: 0.55rem;
  }
  .still {
    position: relative;
    overflow: hidden;
    aspect-ratio: 16/9;
    border-radius: 0.6rem;
    background: var(--control);
  }
  .still :global(.thumb) {
    width: 100%;
    height: 100%;
    border-radius: 0;
  }
  .still .bar {
    position: absolute;
    inset: auto 0.5rem 0.45rem;
    width: auto;
    background: #ffffff4d;
  }
  .mark {
    position: absolute;
    top: 0.45rem;
    right: 0.45rem;
    display: grid;
    place-items: center;
    width: 1.9rem;
    height: 1.9rem;
    border-radius: 50%;
    color: white;
    background: #101018c9;
  }
  .episode.added {
    opacity: 1;
  }
  .added .mark {
    background: var(--accent);
    color: var(--bg);
  }
  .episode {
    padding: 0.5rem 0.5rem 0.6rem;
    border-radius: 0.95rem;
  }
  .episode:hover:enabled {
    background: var(--hover);
    color: inherit;
  }
  .episode.now {
    background: var(--active);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  .watched .still {
    opacity: 0.55;
  }
  .watched:hover .still {
    opacity: 1;
  }
  b,
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  b {
    font-weight: 600;
  }
  .episode :is(b, small) {
    padding-inline: 0.2rem;
  }
  small {
    min-height: 1.3em;
    font-size: 0.9rem;
  }
  em {
    color: var(--accent);
    font-style: normal;
    font-weight: 600;
  }
  .none {
    grid-column: 1 / -1;
    padding: 2rem 0;
  }
  @media (prefers-reduced-motion: no-preference) {
    .poster {
      transition: transform 0.16s;
    }
    button:hover > .poster {
      transform: translateY(-0.25rem);
    }
  }
  @media (max-width: 735px) {
    .top {
      flex-wrap: wrap;
    }
    .finder {
      flex-basis: 13rem;
    }
    .seasons {
      flex-basis: 100%;
      max-width: none;
      order: 1;
    }
  }
</style>
