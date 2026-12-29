<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import ListStatus from '../parts/ListStatus.svelte'
  import ListFilter from '../parts/ListFilter.svelte'
  import { matches, type Filter } from '../discovery/filter'
  import { lists } from '../state/tracking.svelte'
  import { genre } from '../lib/artwork'
  import { router } from '../state/router.svelte'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import { dateKey, dayAt, seasons } from '../discovery/anime'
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
  const feed = new Resource((signal) => {
    const mode = d.mode
    if (mode === 'saved') return
    if (mal) return load('mal', { page: d.page, category: d.category }, signal)
    const order = {
      trending: 'TRENDING_DESC',
      ranking: 'SCORE_DESC',
      current: 'POPULARITY_DESC',
      upcoming: 'POPULARITY_DESC',
      search: 'SEARCH_MATCH',
    }
    return load(
      'browse',
      {
        page: d.page,
        sort: [order[mode]],
        genre: d.genre || undefined,
        ...(mode === 'current' ? { ...d.period } : {}),
        ...(mode === 'search' ? { search: d.term } : {}),
        ...(mode === 'upcoming'
          ? { status: 'NOT_YET_RELEASED', after: dateKey(dayAt(d.today, -1)) }
          : {}),
      },
      signal,
    )
  })
  let cards = $derived(
    (d.mode === 'saved' ? d.saved : feed.data?.Page.media)?.filter((a) => matches(a, filter)),
  )
  function go(page: number) {
    d.page = page
    router.body.scrollTop = 0
  }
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
          ? (anime.mal?.rank ?? (d.page - 1) * 30 + feed.data!.Page.media.indexOf(anime) + 1)
          : undefined}
        upcoming={d.mode === 'upcoming'}
      />
    {/each}
  </div>
{:else if cards && !(privateFilter && lists.some((l) => l.loading || l.error))}
  <div class="empty reveal">
    <h2>
      {t(
        filter !== 'all' && d.mode !== 'saved'
          ? 'lists.noPage'
          : d.mode === 'saved' && !d.saved.length
            ? 'discovery.noSaved'
            : 'discovery.noResults',
      )}
    </h2>
  </div>
{/if}
{#if d.mode !== 'saved' && (d.page > 1 || feed.data?.Page.pageInfo.hasNextPage)}
  <div class="actions pages">
    <button
      class="icon"
      aria-label={t('discovery.previous')}
      disabled={d.page <= 1}
      onclick={() => go(d.page - 1)}><ChevronLeft /></button
    >
    {d.page}
    <button
      class="icon"
      aria-label={t('discovery.next')}
      disabled={!feed.data?.Page.pageInfo.hasNextPage}
      onclick={() => go(d.page + 1)}><ChevronRight /></button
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
