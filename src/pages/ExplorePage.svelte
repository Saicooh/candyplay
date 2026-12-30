<script lang="ts">
  import { dialogs } from '../state/dialogs.svelte'
  import { ChevronLeft, ChevronRight, ListPlus } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import ListStatus from '../parts/ListStatus.svelte'
  import ListFilter from '../parts/ListFilter.svelte'
  import { matches, type Filter } from '../discovery/filter'
  import { listed, scan, type Ids } from '../discovery/listing'
  import { library } from '../state/library.svelte'
  import { lists } from '../state/tracking.svelte'
  import { genre } from '../lib/artwork'
  import { router } from '../state/router.svelte'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import { dateKey, dayAt, seasons, type Card } from '../discovery/anime'
  import { categories } from '../discovery/mal'
  import { discovery as d, Resource } from '../discovery/state.svelte'

  let filter = $state<Filter>('all')
  let privateFilter = $derived(filter === 'mine' || filter === 'outside')

  const tabs = ['trending', 'ranking', 'current', 'upcoming', 'saved'] as const
  const genres = [
    'Action',
    'Adventure',
    'Comedy',
    'Drama',
    'Ecchi',
    'Fantasy',
    'Horror',
    'Mahou Shoujo',
    'Mecha',
    'Music',
    'Mystery',
    'Psychological',
    'Romance',
    'Sci-Fi',
    'Slice of Life',
    'Sports',
    'Supernatural',
    'Thriller',
  ].sort((a, b) => genre(a).localeCompare(genre(b), locale))
  const year = new Date().getFullYear()
  const years = Array.from({ length: year + 2 - 1940 + 1 }, (_, i) => year + 2 - i)
  let mal = $derived(d.mode === 'ranking' && d.ranking === 'mal')
  function source(value: 'anilist' | 'mal') {
    if (d.ranking === value) return
    d.ranking = value
    go(1)
  }
  let connected = $derived(lists.filter((l) => l.accountId))
  let waiting = $derived(privateFilter && connected.some((l) => l.loading))
  // AniList can filter by ID, so a match on a distant page appears on the first one.
  // As text, an update that leaves the same IDs does not repeat the request.
  let chosen = $derived.by(() => {
    let ids: Ids = {}
    if (filter === 'mine') ids = listed(connected)
    else if (filter === 'outside')
      ids = { notIds: connected.find((l) => l.provider === 'anilist')?.entries.map((e) => e.id) }
    else if (filter === 'available')
      ids = {
        ids: [...d.local].flatMap(([id, { episode }]) =>
          typeof id === 'number' && !library.unavailable(episode) ? id : [],
        ),
      }
    return JSON.stringify(ids)
  })
  const feed = new Resource((signal) => {
    const mode = d.mode
    if (mode === 'saved' || waiting) return
    const { page: from, category } = d
    const kind = filter
    const keep = (a: Card) => matches(a, kind)
    if (mal)
      return scan(async (page) => (await load('mal', { page, category }, signal)).Page, from, keep)
    const order = {
      trending: 'TRENDING_DESC',
      ranking: 'SCORE_DESC',
      current: 'POPULARITY_DESC',
      upcoming: 'POPULARITY_DESC',
      search: 'SEARCH_MATCH',
    }
    const { rest, ...ids }: Ids = JSON.parse(chosen)
    const variables = {
      sort: [order[mode]],
      genre: d.genre || undefined,
      ...(mode === 'current' ? { ...d.period } : {}),
      ...(mode === 'search' ? { search: d.term } : {}),
      ...(mode === 'upcoming' ? { status: 'NOT_YET_RELEASED', after: dateKey(dayAt(d.today, -1)) } : {}),
    }
    const read = async (page: number, ids: Ids) =>
      (await load('browse', { page, ...variables, ...ids }, signal)).Page
    return scan(
      async (page) => {
        const found = await read(page, ids)
        if (page > 1 || !rest?.length) return found
        return { ...found, media: [...found.media, ...(await read(1, { ids: rest })).media] }
      },
      from,
      keep,
    )
  })
  let cards = $derived(
    (d.mode === 'saved' ? d.saved : feed.data?.media)?.filter((a) => matches(a, filter)),
  )
  // Empty pages are skipped, so the previous page is not always the one before.
  let trail: number[] = []
  function go(page: number) {
    if (page === 1) trail = []
    d.page = page
    router.body.scrollTop = 0
  }
  function forward() {
    trail.push(d.page)
    go((feed.data?.page ?? d.page) + 1)
  }
  const back = () => go(trail.pop() ?? Math.max(1, d.page - 1))
  let more = $derived(!!feed.data?.pageInfo.hasNextPage)
</script>

<div class="heading">
  <h1>{t('places.explore')}</h1>
  <div class="tabs">
    {#each tabs as tab}
      <button
        class={{ active: d.mode === tab }}
        aria-pressed={d.mode === tab}
        onclick={() => d.choose(tab)}>{t(`discovery.${tab}`)}</button
      >
    {/each}
  </div>
</div>
<div class="actions filters">
  <button class="btn plain" onclick={() => dialogs.show('sequels')}
    ><ListPlus />{t('dialogs.sequels.title')}</button
  >
  {#if d.mode === 'search'}<h2>{t('places.results')}: {d.term}</h2>{/if}
  {#if d.mode === 'current'}
    <select aria-label={t('discovery.current')} bind:value={d.period.season} onchange={() => go(1)}>
      {#each seasons as season}<option value={season}>{t(`discovery.${season}`)}</option>{/each}
    </select>
    <select aria-label={t('discovery.year')} bind:value={d.period.year} onchange={() => go(1)}>
      {#each years as y}<option value={y}>{y}</option>{/each}
    </select>
  {/if}
  {#if mal}
    <select aria-label={t('discovery.malFormat.all')} bind:value={d.category} onchange={() => go(1)}>
      {#each categories as category}
        <option value={category}>{t(`discovery.malFormat.${category}`)}</option>
      {/each}
    </select>
  {:else if d.mode !== 'saved'}
    <select aria-label={t('discovery.genres')} bind:value={d.genre} onchange={() => go(1)}>
      <option value="">{t('discovery.genres')}</option>
      {#each genres as g}<option value={g}>{genre(g)}</option>{/each}
    </select>
  {:else}
    <p>{t('discovery.savedNote')}</p>
  {/if}
  <ListFilter bind:value={filter} onchange={() => go(1)} />
  {#if d.mode === 'ranking'}
    <div class="sources" role="group" aria-label={t('discovery.rankingSource')}>
      <button aria-pressed={!mal} onclick={() => source('anilist')}>
        <img src="/anilist.png" alt="" />AniList
      </button>
      <button aria-pressed={mal} onclick={() => source('mal')}>
        <img src="/myanimelist.svg" alt="" />MyAnimeList
      </button>
    </div>
  {:else if d.mode !== 'saved'}
    <small>AniList</small>
  {/if}
</div>

{#if privateFilter}<ListStatus />{/if}
<FeedStatus resource={feed} service={mal ? 'MyAnimeList' : 'AniList'} />
{#if feed.busy}
  <div class="shelf" aria-busy="true"><CardPlaceholders count={12} /></div>
{:else if cards?.length}
  <div class="shelf">
    {#each cards as anime (anime.id)}
      <AnimeCard
        {anime}
        rank={d.mode === 'ranking'
          ? (anime.mal?.rank ??
            (filter === 'all' ? (d.page - 1) * 30 + feed.data!.media.indexOf(anime) + 1 : undefined))
          : undefined}
        upcoming={d.mode === 'upcoming'}
      />
    {/each}
  </div>
{:else if cards && !(privateFilter && lists.some((l) => l.loading || l.error))}
  <div class="empty reveal">
    {#if more}
      <h2>{t('lists.noPages', { from: d.page, to: feed.data!.page })}</h2>
      <button class="btn" onclick={forward}>{t('lists.keepLooking')}</button>
    {:else}
      <h2>
        {t(d.mode === 'saved' && !d.saved.length ? 'discovery.noSaved' : 'discovery.noResults')}
      </h2>
    {/if}
  </div>
{/if}
{#if d.mode !== 'saved' && (d.page > 1 || more)}
  <div class="actions pages">
    <button class="icon" aria-label={t('discovery.previous')} disabled={d.page <= 1} onclick={back}
      ><ChevronLeft /></button
    >
    {feed.data?.page ?? d.page}
    <button class="icon" aria-label={t('discovery.next')} disabled={!more} onclick={forward}
      ><ChevronRight /></button
    >
  </div>
{/if}

<style>
  .heading,
  .filters {
    flex-wrap: wrap;
  }
  .filters {
    margin-bottom: 1.65rem;
  }
  .shelf {
    align-items: start;
  }
  h2 {
    overflow-wrap: anywhere;
  }
  small,
  .sources {
    margin-left: auto;
  }
  .sources {
    display: flex;
    gap: 0.4rem;
  }
  .sources button {
    background: var(--control);
    padding: 0 1rem;
    min-height: 2.7rem;
    color: var(--secondary);
    border-radius: 0.55rem;
  }
  .sources button:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .sources button[aria-pressed='true'] {
    background: var(--active);
    color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .sources img {
    width: 1.45rem;
    height: 1.45rem;
    border-radius: 0.32rem;
    object-fit: contain;
  }
  .pages {
    margin-top: 1.8rem;
    justify-content: center;
  }
  @media (max-width: 1000px) {
    .heading .tabs {
      margin-left: 0;
      gap: 1.1rem;
      flex-wrap: wrap;
    }
  }
</style>
