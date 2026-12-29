<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import { dayAt, windowFor } from '../discovery/anime'
  import { discovery, Resource } from '../discovery/state.svelte'

  const weekday = new Intl.DateTimeFormat(locale, { weekday: 'short' })
  const month = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' })
  let selected = $derived(discovery.selected ?? discovery.today)
  let start = $derived(dayAt(selected, -((new Date(selected).getDay() + 6) % 7)))
  let week = $derived(Array.from({ length: 7 }, (_, i) => dayAt(start, i)))
  function select(day: number) {
    discovery.selected = day === discovery.today ? undefined : day
  }
  const feed = new Resource(async () => {
    const window = windowFor(selected)
    const { today } = await load('day', { ...window, page: 1 })
    const shows = [...today.airingSchedules]
    let more = today.pageInfo.hasNextPage
    for (let page = 2; more; page++) {
      const { today } = await load('day', { ...window, page })
      shows.push(...today.airingSchedules)
      more = today.pageInfo.hasNextPage && today.airingSchedules.length > 0
    }
    return shows
  })
  let shows = $derived(feed.data?.filter((s) => discovery.visible(s.media)))
</script>

<div class="heading">
  <h1>{t('places.calendar')}</h1>
  <div class="actions">
    <button class="btn" onclick={() => select(discovery.today)}>{t('format.today')}</button>
    <button class="icon" aria-label={t('discovery.prevWeek')} onclick={() => select(dayAt(selected, -7))}
      ><ChevronLeft /></button
    >
    <h3>{month.format(selected)}</h3>
    <button class="icon" aria-label={t('discovery.nextWeek')} onclick={() => select(dayAt(selected, 7))}
      ><ChevronRight /></button
    >
  </div>
</div>
<div class="week">
  {#each week as day}
    <button
      class={{ active: day === selected, today: day === discovery.today }}
      aria-pressed={day === selected}
      aria-label={new Date(day).toLocaleDateString(locale, { dateStyle: 'full' })}
      onclick={() => select(day)}
    >
      {weekday.format(day)} <strong>{new Date(day).getDate()}</strong>
    </button>
  {/each}
</div>
<p>
  AniList · {t('discovery.localTime')} · {Intl.DateTimeFormat()
    .resolvedOptions()
    .timeZone.replaceAll('_', ' ')}
</p>
<FeedStatus resource={feed} />
{#if feed.busy || shows?.length}
  <div class="schedule" aria-busy={feed.busy}>
    {#if feed.busy}
      <CardPlaceholders count={8} airing />
    {:else if shows}
      {#each shows as airing}<AnimeCard anime={airing.media} {airing} />{/each}
    {/if}
  </div>
{:else if shows}
  <div class="empty reveal"><h2>{t('discovery.noShows')}</h2></div>
{/if}

<style>
  .heading {
    justify-content: space-between;
    flex-wrap: wrap;
  }
  .actions h3 {
    min-width: 9rem;
    text-align: center;
  }
  .actions h3:first-letter {
    text-transform: uppercase;
  }
  .week {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 0.72rem;
  }
  .week button {
    flex-direction: column;
    gap: 0.25rem;
    background: var(--control);
    padding: 0.8rem 0;
    text-transform: capitalize;
    color: var(--secondary);
    border-radius: 0.7rem;
  }
  .week strong {
    font-size: 1.45rem;
    color: var(--fg);
  }
  .week .active {
    background: var(--active);
    box-shadow: inset 0 0 0 1.5px var(--accent);
  }
  .week button:hover,
  .week .active,
  .week .today strong,
  .week .active strong {
    color: var(--accent);
  }
  p {
    margin: 1.5rem 0;
    font-size: 0.94rem;
  }
  .schedule {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(21rem, 1fr));
    gap: 2rem var(--gap);
  }
  @media (max-width: 760px) {
    .actions {
      gap: 0.24rem;
    }
    .schedule {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
