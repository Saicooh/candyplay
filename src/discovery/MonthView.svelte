<script lang="ts">
  import { tick } from 'svelte'
  import { ChevronDown, ChevronUp } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import { dayAt } from './anime'
  import { clampDay, gridFor, samePeriod, shiftMonth, type Level } from './calendar'

  let {
    selected,
    today,
    onselect,
  }: {
    selected: number
    today: number
    onselect: (day: number) => void
  } = $props()
  const month = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' })
  const short = new Intl.DateTimeFormat(locale, { month: 'short' })
  const weekday = new Intl.DateTimeFormat(locale, { weekday: 'short' })
  const full = new Intl.DateTimeFormat(locale, { dateStyle: 'full' })
  const labels = {
    day: ['discovery.prevMonth', 'discovery.nextMonth'],
    month: ['discovery.prevYear', 'discovery.nextYear'],
    year: ['discovery.prevYears', 'discovery.nextYears'],
  } as const
  // Browse without changing the schedule until the user picks a day.
  let cursor = $derived(selected)
  let level = $state<Level>('day')
  let cells = $derived(gridFor(cursor, level))
  let page = $derived({ day: 1, month: 12, year: 120 }[level])
  let year = $derived(new Date(cursor).getFullYear())
  let title = $derived(level === 'day' ? month.format(cursor) : String(year))
  let action = $derived(t(level === 'day' ? 'discovery.chooseMonth' : 'discovery.chooseYear'))
  let grid: HTMLDivElement

  function goToday() {
    cursor = today
    level = 'day'
    onselect(today)
  }
  function turn(direction: number) {
    return clampDay(shiftMonth(cursor, direction * page))
  }
  function label(value: number) {
    if (level === 'month') return short.format(value).replace('.', '')
    const date = new Date(value)
    return level === 'day' ? date.getDate() : date.getFullYear()
  }
  function outside(value: number, index: number) {
    if (level === 'day') return !samePeriod(value, cursor, 'month')
    return level === 'year' && (index === 0 || index === 11)
  }
  function atEnd(direction: number) {
    return level === 'year'
      ? Math.floor(new Date(turn(direction)).getFullYear() / 10) === Math.floor(year / 10)
      : samePeriod(turn(direction), cursor, level === 'day' ? 'month' : 'year')
  }
  async function focusCell() {
    await tick()
    grid.querySelector<HTMLButtonElement>('button[tabindex="0"]')?.focus()
  }
  function choose(value: number) {
    cursor = clampDay(value)
    if (level === 'day') onselect(cursor)
    else level = level === 'year' ? 'month' : 'day'
    focusCell()
  }
  function keys(e: KeyboardEvent, index: number) {
    const columns = level === 'day' ? 7 : 4
    const offset = {
      ArrowLeft: -1,
      ArrowRight: 1,
      ArrowUp: -columns,
      ArrowDown: columns,
      Home: -(index % columns),
      End: columns - 1 - (index % columns),
    }[e.key]
    if (offset !== undefined) {
      cursor = clampDay(
        level === 'day'
          ? dayAt(cursor, offset)
          : shiftMonth(cursor, offset * (level === 'year' ? 12 : 1)),
      )
    } else if (e.key === 'PageUp' || e.key === 'PageDown') {
      cursor = turn(e.key === 'PageUp' ? -1 : 1)
    } else if (e.key === 'Escape' && level !== 'day') {
      level = level === 'year' ? 'month' : 'day'
    } else return
    e.preventDefault()
    focusCell()
  }
</script>

<div class="picker reveal">
  <div class="navigation">
    <div class="period" aria-live="polite">
      {#if level === 'year'}
        <h3>{year - (year % 10)} – {year - (year % 10) + 9}</h3>
      {:else}
        <button
          title={action}
          aria-label={title + ' · ' + action}
          onclick={() => {
            level = level === 'day' ? 'month' : 'year'
            focusCell()
          }}><span>{title}</span><ChevronUp size={16} /></button
        >
      {/if}
    </div>
    <button class="go-today" onclick={goToday}>{t('format.today')}</button>
    <button
      class="icon"
      disabled={atEnd(-1)}
      aria-label={t(labels[level][0])}
      title={t(labels[level][0])}
      onclick={() => (cursor = turn(-1))}><ChevronUp /></button
    >
    <button
      class="icon"
      disabled={atEnd(1)}
      aria-label={t(labels[level][1])}
      title={t(labels[level][1])}
      onclick={() => (cursor = turn(1))}><ChevronDown /></button
    >
  </div>
  <div class={['grid', { days: level === 'day' }]} bind:this={grid}>
    {#if level === 'day'}
      {#each cells.slice(0, 7) as day}
        <span aria-hidden="true">{weekday.format(day).replace('.', '')}</span>
      {/each}
    {/if}
    {#each cells as value, i}
      <button
        class={{ outside: outside(value, i), today: samePeriod(value, today, level) }}
        disabled={!samePeriod(value, clampDay(value), level)}
        aria-current={level === 'day' && value === today ? 'date' : undefined}
        aria-label={level === 'day'
          ? full.format(value)
          : level === 'month'
            ? month.format(value)
            : undefined}
        aria-pressed={samePeriod(value, selected, level)}
        tabindex={samePeriod(value, cursor, level) ? 0 : -1}
        onkeydown={(e) => keys(e, i)}
        onclick={() => choose(value)}>{label(value)}</button
      >
    {/each}
  </div>
</div>

<style>
  .picker {
    padding: 1rem;
    border: 1px solid var(--line);
    border-radius: 1rem;
    background: var(--panel);
  }
  .navigation {
    display: flex;
    align-items: center;
    gap: 0.2rem;
    padding: 0 0 0.72rem 0.46rem;
    border-bottom: 1px solid var(--line);
  }
  .period {
    margin-right: auto;
  }
  .period button {
    font-size: 1.1rem;
    font-weight: 600;
    padding: 0.4rem 0;
    gap: 0.42rem;
  }
  .period span:first-letter {
    text-transform: uppercase;
  }
  .go-today {
    background: var(--active);
    color: var(--accent);
    font-size: 0.94rem;
    font-weight: 600;
    min-height: 2rem;
    padding: 0 0.75rem;
    margin-inline: 0.3rem;
  }
  .go-today:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .grid {
    margin-top: 0.72rem;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: repeat(3, 1fr);
    height: 21rem;
    align-items: center;
    justify-items: center;
    font-variant-numeric: tabular-nums;
  }
  .days {
    grid-template-columns: repeat(7, 1fr);
    grid-template-rows: 2.4rem repeat(6, 1fr);
  }
  .grid span {
    font-size: 0.88rem;
    color: var(--secondary);
    font-weight: 600;
  }
  .grid button {
    width: 92%;
    height: 62%;
    border-radius: 0.8rem;
    text-transform: capitalize;
  }
  .days button {
    height: auto;
    width: min(2.7rem, 94%);
    aspect-ratio: 1;
    border-radius: 50%;
  }
  .outside {
    color: var(--muted);
  }
  .today {
    box-shadow: inset 0 0 0 1.5px var(--accent);
    color: var(--accent);
  }
  .grid button:enabled:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .grid button[aria-pressed='true']:enabled {
    color: var(--bg);
    background: var(--accent);
    font-weight: 700;
  }
  .grid button:focus-visible {
    outline-offset: 1px;
  }
  @media (max-width: 1000px) {
    .navigation {
      padding-left: 0.1rem;
    }
    .navigation .icon {
      width: 2rem;
    }
    .period button {
      font-size: 1rem;
      gap: 0.2rem;
    }
    .go-today {
      margin-inline: 0.1rem;
      padding-inline: 0.5rem;
    }
  }
  @media (max-width: 760px), (max-height: 590px) {
    .picker {
      padding: 0.75rem;
    }
    .grid {
      height: 17.5rem;
    }
    .days button {
      width: min(2.35rem, 94%);
    }
  }
</style>
