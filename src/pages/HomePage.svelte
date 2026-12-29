<script lang="ts">
  import { FolderOpen, Library } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Hero from '../parts/Hero.svelte'
  import Carousel from '../parts/Carousel.svelte'
  import ResumeCard from '../parts/ResumeCard.svelte'
  import SeriesCard from '../parts/SeriesCard.svelte'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import {
    dateKey,
    dayAt,
    homeRows,
    rows,
    seasonAt,
    windowFor,
    type Card,
    type Row,
  } from '../discovery/anime'
  import { discovery, Resource } from '../discovery/state.svelte'

  let watching = $derived(library.visible.filter((s) => s.status === 'watching'))
  let first = $derived(
    watching[0] ??
      library.visible.find((s) => s.status === 'pending') ??
      library.visible.find((s) => s.status !== 'paused'),
  )
  let others = $derived(watching.slice(1))
  let pending = $derived(library.visible.filter((s) => s.status === 'pending' && s !== first))
  let period = $derived(seasonAt(discovery.today))
  const feed = new Resource((signal) => {
    if (!preferences.saved.metadata) return
    const day = discovery.today
    return load('home', { ...windowFor(day), ...period, after: dateKey(dayAt(day, -1)) }, signal)
  })
  let shelves = $derived.by(() => {
    if (!feed.data) return
    const exclude = new Set<Card['id']>()
    for (const [id, { series }] of discovery.local)
      if (series === first || series.status === 'watching' || series.status === 'pending')
        exclude.add(id)
    return homeRows(feed.data, exclude, discovery.now, discovery.visible)
  })
  function explore(mode: Row) {
    discovery.choose(mode)
    discovery.period = { ...period }
    router.go('explore')
  }
  function calendar() {
    discovery.selected = undefined
    router.go('calendar')
  }
</script>

{#if first}
  <Hero s={first} />
{:else}
  <div class="actions fallback">
    {#if !library.series.length}
      <button class="btn" onclick={() => router.go('folders')}
        ><FolderOpen />{t('folders.unidentified', { n: library.db.items.length })}</button
      >
    {:else}
      <button class="btn" onclick={() => router.go('library')}><Library />{t('library.viewAll')}</button>
    {/if}
  </div>
{/if}

{#if others.length}
  <Carousel
    wide
    title={t('discovery.resume')}
    action={t('discovery.all')}
    open={() => {
      router.go('library')
      router.tab = 'watching'
    }}
  >
    {#each others as s (s.title)}<ResumeCard {s} />{/each}
  </Carousel>
{/if}
<FeedStatus resource={feed} />
{#if feed.busy || shelves}
  {#if feed.busy || shelves?.today.length}
    <Carousel
      wide
      busy={feed.busy}
      title={t('discovery.today')}
      action={t('places.calendar')}
      open={calendar}
    >
      {#if feed.busy}
        <CardPlaceholders count={4} airing />
      {:else if shelves}
        {#each shelves.today as airing (airing.media.id)}<AnimeCard
            anime={airing.media}
            {airing}
          />{/each}
      {/if}
    </Carousel>
  {/if}
  {#each rows as row}
    {#if feed.busy || shelves?.[row].length}
      <Carousel
        busy={feed.busy}
        title={row === 'current'
          ? t(`discovery.${period.season}`) + ' ' + period.year
          : t(`discovery.${row}`)}
        action={t(row === 'current' ? 'discovery.season' : 'discovery.all')}
        open={() => explore(row)}
      >
        {#if feed.busy}
          <CardPlaceholders count={7} />
        {:else if shelves}
          {#each shelves[row] as anime (anime.id)}<AnimeCard
              {anime}
              upcoming={row === 'upcoming'}
            />{/each}
        {/if}
      </Carousel>
    {/if}
  {/each}
{/if}
{#if pending.length}
  <Carousel
    title={t('discovery.unstarted')}
    action={t('discovery.all')}
    open={() => {
      router.go('library')
      router.tab = 'pending'
    }}
  >
    {#each pending.slice(0, 14) as s (s.title)}<SeriesCard {s} />{/each}
  </Carousel>
{/if}

<style>
  .fallback {
    margin: 1.65rem 0;
  }
</style>
