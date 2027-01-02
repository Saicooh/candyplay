<script lang="ts">
  import { MonitorPlay } from '@lucide/svelte'
  import { nameOf, type Card } from '../discovery/anime'
  import { discovery } from '../discovery/state.svelte'
  import type { WatchState } from '../lib/activity'
  import { genre } from '../lib/artwork'
  import { decimal, locale, t } from '../lib/i18n'
  import { combine, listPosters, maximum, type Entry, type Provider } from '../lib/lists'
  import { countStates, ranked, summarize, watchedMinutes } from '../lib/stats'
  import type { Series } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import { lists } from '../state/tracking.svelte'
  import Year from './Year.svelte'
  import Artwork from './Artwork.svelte'
  import Columns from './Columns.svelte'
  import RemotePoster from './RemotePoster.svelte'

  let { choose }: { choose: (provider: Provider, status: WatchState) => void } = $props()
  type Item = { card: Card; entry: Entry; small: (string | null)[]; large: (string | null)[] }

  const format = new Intl.NumberFormat(locale)
  const time = (minutes: number) =>
    t('lists.time', {
      hours: format.format(Math.floor(minutes / 60)),
      minutes: Math.floor(minutes % 60),
    })
  const hours = (minutes: number) =>
    minutes < 60 ? time(minutes) : t('lists.hours', { n: format.format(Math.floor(minutes / 60)) })
  const seconds = (s: Series) =>
    s.items.reduce((n, e) => n + (e.variants ?? [e]).reduce((v, m) => v + (m.seconds ?? 0), 0), 0)

  let connected = $derived(lists.filter((l) => l.accountId))
  let picked = $state(router.showYear ? 'local' : localStorage.getItem('statsSource'))
  let list = $derived(
    picked === 'local' ? undefined : (connected.find((l) => l.provider === picked) ?? connected[0]),
  )
  function pick(source: Provider | 'local') {
    picked = source
    localStorage.setItem('statsSource', source)
  }

  let items = $derived.by<Item[]>(() => {
    if (!list) return []
    return combine(connected).flatMap((row) => {
      const account = row.accounts.find((a) => a.provider === list.provider)
      if (!account || !discovery.visible(row.card)) return []
      const { card } = row
      return [
        { card, entry: account.entry, small: listPosters(row, true), large: listPosters(row, false) },
      ]
    })
  })
  let stats = $derived(list && summarize(list.entries, list.scale))
  let favorites = $derived(ranked(items, (e) => e.score))
  let longest = $derived(ranked(items, watchedMinutes).slice(0, 5))
  let genres = $derived(stats?.genres.slice(0, 7) ?? [])
  let local = $derived.by(() => {
    const series = library.visible
      .map((s) => ({ s, watched: s.items.filter((e) => e.watched).length, minutes: seconds(s) / 60 }))
      .sort((a, b) => b.minutes - a.minutes || b.watched - a.watched || b.s.played - a.s.played)
    return {
      series,
      episodes: series.reduce((n, r) => n + r.watched, 0),
      minutes: series.reduce((n, r) => n + r.minutes, 0),
    }
  })
  let minutes = $derived(stats?.minutes ?? local.minutes)
  let episodes = $derived(stats?.episodes ?? local.episodes)
  let counts = $derived(
    countStates(list ? list.entries.map((e) => e.status) : library.visible.map((s) => s.status)).filter(
      (c) => c.n,
    ),
  )
  let finished = $derived(counts.find((c) => c.status === 'finished')?.n ?? 0)
  let days = $derived(Math.round(minutes / 1440))

  // The backdrop starts after the favorites, which already have their own row.
  const WALL = 30
  let wall = $derived.by(() => {
    const rest = favorites.slice(10)
    const pool = (rest.length >= 12 ? rest : items).filter((i) => i.small.length).slice(0, WALL)
    return pool.length < 12 ? pool : Array.from({ length: WALL }, (_, i) => pool[i % pool.length])
  })
  let few = $derived((list ? wall.length : library.visible.length) < 12)
</script>

{#if connected.length}
  <div class="sources" role="group" aria-label={t('lists.account')}>
    {#each connected as l (l.provider)}
      <button aria-pressed={list === l} onclick={() => pick(l.provider)}>
        <img src={l.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
        {l.name}<small>{format.format(l.entries.length)}</small>
      </button>
    {/each}
    <button aria-pressed={!list} onclick={() => pick('local')}>
      <MonitorPlay />{t('places.mine')}<small>{format.format(library.visible.length)}</small>
    </button>
  </div>
{/if}

<section class="summary-card">
  <div class="top">
    <div class={{ wall: true, few }} aria-hidden="true">
      <div>
        {#if list}
          {#each wall as { card, small }, i (i)}
            <span class="poster"><RemotePoster title={nameOf(card)} sources={small} /></span>
          {/each}
        {:else}
          {#each library.visible.slice(0, few ? 6 : WALL) as s (s.title)}
            <span class="poster"><Artwork item={s.current} /></span>
          {/each}
        {/if}
      </div>
    </div>
    <div class="copy">
      {#if minutes >= 1}
        <p>{t(list ? 'lists.viewed' : 'lists.actual')}</p>
        <strong class="total" title={list ? time(minutes) : t('lists.measured')}>
          {hours(minutes)}
        </strong>
        {#if days}<p>{t('lists.nonstop', { n: days })}</p>{/if}
      {:else}
        <p>{t('lists.watched')}</p>
        <strong class="total">{format.format(episodes)}</strong>
      {/if}
      <div class="figures">
        {#if minutes >= 1}
          <span><b>{format.format(episodes)}</b>{t('lists.watched')}</span>
        {:else}
          <span>
            <b>{format.format(list ? list.entries.length : library.visible.length)}</b>{t(
              'lists.series',
            )}
          </span>
        {/if}
        <span><b>{format.format(finished)}</b>{t('lists.completed')}</span>
        {#if list && stats?.average}
          <span>
            <b>
              {stats.average.toLocaleString(locale, { maximumFractionDigits: 2 })}<em>
                / {maximum(list.scale)}
              </em>
            </b>{t('lists.average')}
          </span>
        {/if}
      </div>
    </div>
  </div>
  {#if counts.length}
    <div class="split" aria-hidden="true">
      {#each counts as { status, n } (status)}
        <i class={status} style:flex-grow={n}></i>
      {/each}
    </div>
    <div class="states">
      {#each counts as { status, n } (status)}
        {#snippet text()}
          <i class={status}></i>{t(`dialogs.activity.states.${status}`)}<b>{format.format(n)}</b>
        {/snippet}
        {#if list}
          <button onclick={() => list && choose(list.provider, status)}>{@render text()}</button>
        {:else}
          <span>{@render text()}</span>
        {/if}
      {/each}
    </div>
  {/if}
</section>

{#if !list}<Year />{/if}

{#snippet meter(n: number, total: number)}
  <span class="bar wide"><i style:width={(100 * n) / (total || 1) + '%'}></i></span>
{/snippet}

{#if list && stats}
  <div class="panels">
    {#if stats.scores.length}
      <div class="panel"><Columns title={t('lists.scores')} bars={stats.scores} numbered /></div>
    {/if}
    {#if stats.years.length}
      <div class="panel"><Columns title={t('lists.years')} bars={stats.years} /></div>
    {/if}
    {#if genres.length}
      <section class="panel">
        <h3>{t('lists.genres')}</h3>
        <ul class="genres">
          {#each genres as { name, n } (name)}
            <li>
              <span>{genre(name)}</span><b>{format.format(n)}</b>{@render meter(n, genres[0].n)}
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if longest.length}
      <section class="panel">
        <h3>{t('lists.longest')}</h3>
        <div class="longest">
          {#each longest as { card, entry, small } (entry.id)}
            <button class="entry" onclick={() => dialogs.show('anime', { anime: card })}>
              <span class="poster"><RemotePoster title={nameOf(card)} sources={small} /></span>
              <span class="grow">
                <strong>{nameOf(card)}</strong>
                <small>{t('counts.episodes', { n: entry.progress })}</small>
              </span>
              <b>{hours(watchedMinutes(entry))}</b>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  </div>
  {#if favorites.length}
    <h2>{t('lists.favorites')}</h2>
    <div class="favorites">
      {#each favorites.slice(0, 10) as { card, entry, large } (entry.id)}
        <button class="card" title={nameOf(card)} onclick={() => dialogs.show('anime', { anime: card })}>
          <div class="poster">
            <RemotePoster title={nameOf(card)} sources={large} />
            <span class="score">{decimal(entry.score)}</span>
          </div>
          <h3>{nameOf(card)}</h3>
        </button>
      {/each}
    </div>
  {/if}
{:else if local.series.length}
  <h2>{t('lists.most')}</h2>
  <div class="mine">
    {#each local.series.slice(0, 12) as { s, watched, minutes } (s.title)}
      <button class="entry panel" data-series={s.title} onclick={() => router.open(s)}>
        <span class="poster"><Artwork item={s.current} /></span>
        <span class="grow">
          <strong>{s.title}</strong>
          <small>{t('series.watched', { watched, total: s.items.length })}</small>
          {@render meter(watched, s.items.length)}
        </span>
        {#if minutes >= 1}<b>{hours(minutes)}</b>{/if}
      </button>
    {/each}
  </div>
{/if}

<style>
  .sources {
    display: flex;
    flex-wrap: wrap;
    gap: 0.65rem;
    margin-bottom: 1.25rem;
  }
  .sources button {
    gap: 0.6rem;
    min-height: 2.6rem;
    padding: 0 0.95rem;
    border: 1px solid var(--line);
    border-radius: 0.63rem;
    color: var(--secondary);
    font-size: 0.95rem;
  }
  .sources button:hover {
    background: var(--control);
  }
  .sources button[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--active);
    color: var(--fg);
    font-weight: 600;
  }
  .sources img {
    width: 1.35rem;
    border-radius: 0.3rem;
  }
  small {
    color: var(--muted);
    font-weight: 400;
  }
  .summary-card,
  .panel {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 1rem;
  }
  .summary-card {
    --finished: var(--pink-line, var(--pink));
    --rewatching: #4f8df0;
    --watching: #2fae86;
    --paused: #c98a2b;
    --dropped: #9a72e8;
    overflow: hidden;
    padding-bottom: 1.1rem;
  }
  :global(.light) .summary-card {
    --rewatching: #2f6fd6;
    --watching: #1f9672;
    --paused: #b87a16;
    --dropped: #7a4fd0;
  }
  .top {
    position: relative;
    display: flex;
    align-items: center;
    min-height: 18.5rem;
    overflow: hidden;
  }
  .copy {
    position: relative;
    padding: 1.6rem 1.9rem;
  }
  .copy p {
    color: var(--secondary);
    font-size: 1rem;
  }
  .total {
    display: block;
    margin: 0.1rem 0 0.25rem;
    font-size: 4.2rem;
    line-height: 1.1;
    letter-spacing: -0.045em;
  }
  .figures {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem 2.4rem;
    margin-top: 1.5rem;
  }
  .figures span {
    color: var(--secondary);
    font-size: 0.94rem;
  }
  .figures b {
    display: block;
    color: var(--fg);
    font-size: 1.5rem;
    letter-spacing: -0.025em;
  }
  .figures em {
    margin-left: 0.35rem;
    color: var(--muted);
    font-size: 1rem;
    font-style: normal;
    font-weight: 400;
  }
  .wall {
    position: absolute;
    inset: 0 0 0 36%;
    overflow: hidden;
    mask-image: linear-gradient(90deg, transparent, #000a 34%, #000);
  }
  .wall > div {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 112%;
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 0.7rem;
    transform: translate(-50%, -50%) rotate(-7deg);
  }
  .wall .poster {
    display: block;
    border-radius: 0.5rem;
  }
  .wall.few > div {
    inset: 1.6rem 1.9rem 1.6rem auto;
    width: auto;
    display: flex;
    transform: none;
  }
  .wall.few .poster {
    height: 100%;
    width: auto;
  }
  .split {
    display: flex;
    gap: 2px;
    height: 0.6rem;
    margin: 1.3rem 1.9rem 0;
    border-radius: 1rem;
    overflow: hidden;
  }
  .split i {
    min-width: 0.3rem;
  }
  .finished {
    background: var(--finished);
  }
  .rewatching {
    background: var(--rewatching);
  }
  .watching {
    background: var(--watching);
  }
  .paused {
    background: var(--paused);
  }
  .dropped {
    background: var(--dropped);
  }
  .pending {
    background: color-mix(in srgb, var(--fg) 32%, var(--panel));
  }
  .states {
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem 0.5rem;
    margin: 0.7rem 1.15rem 0;
  }
  .states > * {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    padding: 0.4rem 0.75rem;
    border-radius: 0.5rem;
    color: var(--secondary);
    font-size: 0.94rem;
    font-weight: 400;
  }
  .states button:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .states i {
    width: 0.65rem;
    height: 0.65rem;
    border-radius: 0.2rem;
  }
  .states b {
    color: var(--fg);
    font-weight: 600;
  }
  .panels {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--gap);
    margin-top: var(--gap);
  }
  .panel {
    padding: 1.35rem 1.45rem;
    min-width: 0;
  }
  div.panel {
    display: grid;
  }
  section.panel {
    display: flex;
    flex-direction: column;
  }
  .genres {
    flex: 1;
    display: grid;
    align-content: space-between;
    gap: 0.82rem;
    margin: 1.2rem 0 0;
    padding: 0;
    list-style: none;
  }
  .genres li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.35rem 0.8rem;
    color: var(--secondary);
    font-size: 0.94rem;
  }
  .genres .bar {
    grid-column: 1/-1;
  }
  .genres b,
  .entry b {
    color: var(--fg);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .longest {
    flex: 1;
    display: grid;
    align-content: space-between;
    gap: 0.35rem;
    margin: 0.85rem -0.6rem -0.5rem;
  }
  .entry {
    width: 100%;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.95rem;
    text-align: left;
    font-size: 0.94rem;
    font-weight: 400;
  }
  .longest .entry {
    padding: 0.35rem 0.6rem;
    border-radius: 0.6rem;
  }
  .entry:hover {
    background: var(--hover);
  }
  .entry .poster {
    display: block;
    flex: none;
    width: 2.35rem;
    border-radius: 0.35rem;
  }
  /* The title is already next to these small covers. */
  .entry .poster :global(.no-art strong) {
    display: none;
  }
  .entry strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .entry b {
    white-space: nowrap;
  }
  h2 {
    margin: 1.9rem 0 1.05rem;
  }
  .favorites {
    display: grid;
    grid-template-columns: repeat(10, minmax(0, 1fr));
    gap: var(--gap);
    padding-bottom: 0.5rem;
  }
  .favorites .card {
    align-self: start;
  }
  .favorites h3 {
    margin-top: 0.7rem;
    font-size: 0.98rem;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .score {
    position: absolute;
    left: 0.5rem;
    bottom: 0.5rem;
    padding: 0.15rem 0.5rem;
    border-radius: 0.4rem;
    background: #110f15d9;
    color: #fff;
    font-size: 0.9rem;
    font-weight: 600;
  }
  .mine {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
    gap: var(--gap);
  }
  .mine .entry {
    padding: 0.9rem 1.1rem 0.9rem 0.9rem;
  }
  .mine .poster {
    width: 3.9rem;
  }
  .mine .bar {
    display: block;
    margin-top: 0.6rem;
  }
  @media (max-width: 1500px) {
    .few .poster:nth-last-child(n + 5) {
      display: none;
    }
    .panels {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .favorites {
      grid-template-columns: repeat(8, minmax(0, 1fr));
    }
    .favorites > :nth-child(n + 9) {
      display: none;
    }
  }
  @media (max-width: 1100px) {
    .favorites {
      grid-template-columns: repeat(5, minmax(0, 1fr));
    }
    .favorites > :nth-child(n + 9) {
      display: block;
    }
  }
  @media (max-width: 1000px) {
    .wall {
      left: 52%;
    }
    .wall > div {
      width: 180%;
    }
    .few .poster:nth-last-child(n + 3) {
      display: none;
    }
  }
  @media (max-width: 760px) {
    .panels {
      grid-template-columns: minmax(0, 1fr);
    }
    .total {
      font-size: 3.2rem;
    }
    .wall {
      left: 60%;
    }
  }
</style>
