<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import { genre } from '../lib/artwork'
  import { router } from '../state/router.svelte'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import { dateKey, dayAt, seasons } from '../discovery/anime'
  import { discovery as d, Resource } from '../discovery/state.svelte'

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
  const feed = new Resource(() => {
    const mode = d.mode
    if (mode === 'saved') return
    const order = {
      trending: 'TRENDING_DESC',
      ranking: 'SCORE_DESC',
      current: 'POPULARITY_DESC',
      upcoming: 'POPULARITY_DESC',
      search: 'SEARCH_MATCH',
    }
    return load('browse', {
      page: d.page,
      sort: [order[mode]],
      genre: d.genre || undefined,
      ...(mode === 'current' ? { ...d.period } : {}),
      ...(mode === 'search' ? { search: d.term } : {}),
      ...(mode === 'upcoming' ? { status: 'NOT_YET_RELEASED', after: dateKey(dayAt(d.today, -1)) } : {}),
    })
  })
  let cards = $derived((d.mode === 'saved' ? d.saved : feed.data?.Page.media)?.filter(d.visible))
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
  {#if d.mode === 'search'}<h2>{t('places.results')} · {d.term}</h2>{/if}
  {#if d.mode === 'current'}
    <select aria-label={t('discovery.current')} bind:value={d.period.season} onchange={() => go(1)}>
      {#each seasons as season}<option value={season}>{t(`discovery.${season}`)}</option>{/each}
    </select>
    <select aria-label={t('discovery.year')} bind:value={d.period.year} onchange={() => go(1)}>
      {#each years as y}<option value={y}>{y}</option>{/each}
    </select>
  {/if}
  {#if d.mode !== 'saved'}
    <select aria-label={t('discovery.genres')} bind:value={d.genre} onchange={() => go(1)}>
      <option value="">{t('discovery.genres')}</option>
      {#each genres as g}<option value={g}>{genre(g)}</option>{/each}
    </select>
    <small>AniList</small>
  {:else}
    <p>{t('discovery.savedNote')}</p>
  {/if}
</div>

<FeedStatus resource={feed} />
{#if feed.busy}
  <div class="shelf" aria-busy="true"><CardPlaceholders count={12} /></div>
{:else if cards?.length}
  <div class="shelf">
    {#each cards as anime (anime.id)}
      <AnimeCard
        {anime}
        rank={d.mode === 'ranking'
          ? (d.page - 1) * 30 + feed.data!.Page.media.indexOf(anime) + 1
          : undefined}
        upcoming={d.mode === 'upcoming'}
      />
    {/each}
  </div>
{:else if cards}
  <div class="empty reveal"><h2>{t(d.mode === 'saved' ? 'discovery.noSaved' : 'discovery.noResults')}</h2></div>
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
  h2 {
    overflow-wrap: anywhere;
  }
  small {
    margin-left: auto;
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
