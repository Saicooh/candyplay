<script lang="ts">
  import { ChevronDown, ChevronLeft, ChevronRight } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import ListStatus from '../parts/ListStatus.svelte'
  import ListFilter from '../parts/ListFilter.svelte'
  import { matches, type Filter } from '../discovery/filter'
  import { lists } from '../state/tracking.svelte'
  import AnimeCard from '../discovery/AnimeCard.svelte'
  import CardPlaceholders from '../discovery/CardPlaceholders.svelte'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { load } from '../discovery/api'
  import { dayAt, windowFor } from '../discovery/anime'
  import { clampDay, monday } from '../discovery/calendar'
  import MonthView from '../discovery/MonthView.svelte'
  import { discovery, Resource } from '../discovery/state.svelte'

  let filter = $state<Filter>('all')
  let privateFilter = $derived(filter === 'mine' || filter === 'outside')

  const weekday = new Intl.DateTimeFormat(locale, { weekday: 'short' })
  const month = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' })
  const full = new Intl.DateTimeFormat(locale, { dateStyle: 'full' })
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone.replaceAll('_', ' ')
  let selected = $derived(discovery.selected ?? discovery.today)
  let start = $derived(monday(selected))
  let week = $derived(Array.from({ length: 7 }, (_, i) => dayAt(start, i)))
  function select(day: number) {
    discovery.selected = day === discovery.today ? undefined : day
  }
  const feed = new Resource(async (signal) => {
    const window = windowFor(selected)
    const { today } = await load('day', { ...window, page: 1 }, signal)
    const shows = [...today.airingSchedules]
    let more = today.pageInfo.hasNextPage
    for (let page = 2; more; page++) {
      const { today } = await load('day', { ...window, page }, signal)
      shows.push(...today.airingSchedules)
      more = today.pageInfo.hasNextPage && today.airingSchedules.length > 0
    }
    return shows
  })
  let shows = $derived(feed.data?.filter((s) => matches(s.media, filter, s.episode)))
</script>

<div class="heading">
  <h1>{t('places.calendar')}</h1>
  <div class="tabs">
    <button
      class={{ active: !discovery.monthly }}
      aria-pressed={!discovery.monthly}
      onclick={() => (discovery.monthly = false)}>{t('discovery.week')}</button
    >
    <button
      class={{ active: discovery.monthly }}
      aria-pressed={discovery.monthly}
      onclick={() => (discovery.monthly = true)}>{t('discovery.month')}</button
    >
  </div>
  <ListFilter bind:value={filter} />
  {#if !discovery.monthly}
    <div class="actions">
      <button class="btn" onclick={() => select(discovery.today)}>{t('format.today')}</button>
      <button
        class="icon"
        aria-label={t('discovery.prevWeek')}
        disabled={clampDay(dayAt(start, -1)) >= start}
        onclick={() => select(clampDay(dayAt(selected, -7)))}><ChevronLeft /></button
      >
      <button class="month-title" onclick={() => (discovery.monthly = true)}
        ><span>{month.format(selected)}</span><ChevronDown size={16} /></button
      >
      <button
        class="icon"
        aria-label={t('discovery.nextWeek')}
        disabled={clampDay(dayAt(start, 7)) < dayAt(start, 7)}
        onclick={() => select(clampDay(dayAt(selected, 7)))}><ChevronRight /></button
      >
    </div>
  {/if}
</div>
<div class={{ monthly: discovery.monthly }}>
  {#if discovery.monthly}
    <aside>
      <MonthView {selected} today={discovery.today} onselect={select} />
    </aside>
  {:else}
    <div class="week">
      {#each week as day}
        <button
          class={{ active: day === selected, today: day === discovery.today }}
          disabled={clampDay(day) !== day}
          aria-pressed={day === selected}
          aria-current={day === discovery.today ? 'date' : undefined}
          aria-label={full.format(day)}
          onclick={() => select(day)}
        >
          {weekday.format(day)} <strong>{new Date(day).getDate()}</strong>
        </button>
      {/each}
    </div>
  {/if}
  <div class="agenda">
    {#if discovery.monthly}<h2 aria-live="polite">{full.format(selected)}</h2>{/if}
    <p class="metadata"><b>AniList</b> <span>{t('discovery.localTime')} ({zone})</span></p>
    <FeedStatus resource={feed} />
    {#if privateFilter}<ListStatus />{/if}
    {#if feed.busy || shows?.length}
      <div class="schedule" aria-busy={feed.busy}>
        {#if feed.busy}
          <CardPlaceholders count={8} airing />
        {:else if shows}
          {#each shows as airing}<AnimeCard anime={airing.media} {airing} />{/each}
        {/if}
      </div>
    {:else if shows && !(privateFilter && lists.some((l) => l.loading || l.error))}
      <div class="empty reveal">
        <h2>{t(filter === 'all' ? 'discovery.noShows' : 'discovery.noResults')}</h2>
      </div>
    {/if}
  </div>
</div>

<style>
  .heading {
    flex-wrap: wrap;
  }
  .actions {
    margin-left: auto;
  }
  .month-title {
    min-width: 11rem;
    min-height: 2.5rem;
    font-size: 1.1rem;
    font-weight: 600;
    gap: 0.4rem;
  }
  .month-title span:first-letter,
  .agenda h2:first-letter {
    text-transform: uppercase;
  }
  .monthly {
    display: grid;
    align-items: start;
    grid-template-columns: 24rem minmax(0, 1fr);
    gap: 2rem;
  }
  .monthly p {
    margin-top: 0.4rem;
  }
  .monthly .empty {
    min-height: 13rem;
  }
  .monthly .empty h2 {
    font-size: 1.1rem;
    color: var(--secondary);
  }
  @media (min-height: 600px) {
    aside {
      position: sticky;
      top: 1rem;
    }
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
    grid-template-columns: repeat(auto-fill, minmax(min(21rem, 100%), 1fr));
    gap: 2rem var(--gap);
  }
  @media (max-width: 1000px) {
    .heading .tabs {
      margin-left: 0;
      gap: 1rem;
    }
    .monthly {
      gap: 1.25rem;
      grid-template-columns: 22rem minmax(0, 1fr);
    }
  }
  @media (max-width: 760px) {
    .heading {
      gap: 0.7rem;
    }
    .actions {
      gap: 0.24rem;
    }
    .month-title {
      min-width: 0;
      font-size: 1rem;
    }
    .monthly {
      grid-template-columns: 20rem minmax(0, 1fr);
    }
    .schedule:not(.monthly .schedule) {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @media (max-width: 620px) {
    .monthly {
      grid-template-columns: 1fr;
    }
    aside {
      position: static;
      max-width: 25rem;
      width: 100%;
      margin: auto;
    }
  }
</style>
