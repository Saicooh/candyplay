<script lang="ts">
  import { untrack } from 'svelte'
  import { playback } from '../commands/playback.svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { Download, CalendarDays } from '@lucide/svelte'
  import { t, locale } from '../lib/i18n'
  import { yearStats, type Day } from '../lib/shelves'
  import { native } from '../state/native'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'

  function reveal(section: HTMLElement) {
    if (!router.showYear) return
    router.showYear = false
    section.scrollIntoView({ block: 'center' })
  }

  const now = new Date().getFullYear()
  let rows = $state.raw<Day[]>([])
  let busy = $state(true)
  let saving = $state(false)
  let year = $state(now)
  let years = $derived.by(() => {
    const available = new Set(rows.map(([day]) => Number(day.slice(0, 4))))
    return available.size ? [...available].sort((a, b) => b - a) : [now]
  })
  let stats = $derived(
    yearStats(rows, year, (id) => {
      const m = library.find(id)
      return m && !m.unsure && !library.isHidden(m.title) ? m : undefined
    }),
  )
  let weeks = $derived(stats.cells.at(-1)!.week + 1)
  let time = $derived(
    stats.seconds < 3600
      ? Math.ceil(stats.seconds / 60) + ' min'
      : t('lists.time', {
          hours: Math.floor(stats.seconds / 3600),
          minutes: Math.floor(stats.seconds / 60) % 60,
        }),
  )
  let activity = $derived(
    t('year.episodes', { n: stats.episodes }) + ' · ' + t('year.days', { n: stats.days }),
  )
  const dayLabel = new Intl.DateTimeFormat(locale, {
    weekday: 'short',
    day: 'numeric',
    month: 'long',
    timeZone: 'UTC',
  })
  const month = new Intl.DateTimeFormat(locale, { month: 'short', timeZone: 'UTC' })
  const level = (n: number) => (n >= 5400 ? 4 : n >= 2700 ? 3 : n >= 1200 ? 2 : n > 0 ? 1 : 0)
  const tip = (d: Date, n: number) => dayLabel.format(d) + ' · ' + Math.ceil(n / 60) + ' min'
  $effect(() => {
    if (playback.active) return
    let alive = true
    async function load() {
      try {
        const records = library.sample
          ? library.db.items
              .filter((m) => m.played)
              .map((m) => [new Date(m.played).toLocaleDateString('sv-SE'), m.id, m.position] as Day)
          : native
            ? await invoke<Day[]>('watch_days')
            : []
        if (!alive) return
        rows = records
        untrack(() => {
          if (!years.includes(year)) year = years[0]
        })
      } catch (e) {
        notices.fail(e)
      } finally {
        if (alive) busy = false
      }
    }
    void load()
    return () => {
      alive = false
    }
  })

  async function save() {
    saving = true
    try {
      const canvas = document.createElement('canvas')
      canvas.width = 1200
      canvas.height = 720
      const c = canvas.getContext('2d')!
      const bg = c.createLinearGradient(50, 600, 1150, 0)
      bg.addColorStop(0, '#15141d')
      bg.addColorStop(0.62, '#252033')
      bg.addColorStop(1, '#5b3057')
      c.fillStyle = bg
      c.fillRect(0, 0, 1200, 720)
      const label = (text: string, y: number, size: number, color = '#faf5fc', x = 70) => {
        c.fillStyle = color
        c.font = '600 ' + size + 'px "Segoe UI", sans-serif'
        c.fillText(text, x, y, 1060)
      }
      label('Candyplay', 90, 38, '#ff95b8')
      label(String(year), 145, 115, '#ffb5d3', 850)
      label(t('year.title'), 192, 32, '#e3d8eb')
      label(time, 301, 100)
      label(activity, 366, 34, '#e3d8eb')
      if (stats.top) label(t('year.top', { name: stats.top }), 434, 31)
      stats.cells.forEach(({ n }, i) => {
        const index = i + stats.offset
        c.fillStyle = ['#41394f', '#834469', '#b35780', '#ec78a6', '#ffb0c8'][level(n)]
        c.beginPath()
        c.roundRect(70 + Math.floor(index / 7) * 19.6, 495 + (index % 7) * 21, 16, 16, 4)
        c.fill()
      })
      const png = canvas.toDataURL('image/png')
      if (native) await invoke('save_year', { year, png: png.split(',')[1] })
      else {
        const a = document.createElement('a')
        a.href = png
        a.download = 'Candyplay ' + year + '.png'
        a.click()
      }
    } catch (e) {
      notices.fail(e)
    } finally {
      saving = false
    }
  }
</script>

{#if !busy}
  <section {@attach reveal}>
    <div class="head">
      <CalendarDays />
      <h2>{t('year.title')}</h2>
      <select bind:value={year} aria-label={t('year.choose')}
        >{#each years as y}<option value={y}>{y}</option>{/each}</select
      >
      {#if stats.seconds}<button class="btn plain" onclick={save} disabled={saving}
          ><Download />{t('year.export')}</button
        >{/if}
    </div>
    {#if stats.seconds}
      <div class="figures">
        <b>{time}</b><span>{activity}</span>{#if stats.top}<span
            >{t('year.top', { name: stats.top })}</span
          >{/if}
      </div>
      <div class="calendar" style:--weeks={weeks}>
        {#each stats.cells.filter((cell) => cell.date.getUTCDate() === 1) as cell}
          <small style:grid-column={cell.week + 1} style:grid-row="1">{month.format(cell.date)}</small>
        {/each}
        {#each stats.cells as cell, i}
          <i
            style:grid-column={cell.week + 1}
            style:grid-row={((i + stats.offset) % 7) + 2}
            data-level={level(cell.n)}
            title={tip(cell.date, cell.n)}
          ></i>
        {/each}
      </div>
      <div class="legend">
        <small>{t('year.less')}</small>{#each [0, 1, 2, 3, 4] as n}<i data-level={n}></i>{/each}<small
          >{t('year.more')}</small
        >
      </div>
    {/if}
    <small>{library.sample ? t('year.demo') : t('year.local')}</small>
  </section>
{/if}

<style>
  section {
    margin-top: 1.25rem;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 1rem;
    padding: 1.4rem;
  }
  .head,
  .figures,
  .legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.8rem;
  }
  .head > :global(svg),
  b {
    color: var(--accent);
  }
  h2 {
    font-size: 1.25rem;
    margin-right: auto;
  }
  .figures {
    margin: 1.2rem 0;
    column-gap: 1.5rem;
    overflow-wrap: anywhere;
  }
  b {
    font-size: 1.45rem;
  }
  .calendar {
    display: grid;
    grid-template-columns: repeat(var(--weeks), minmax(0, 1fr));
    gap: clamp(2px, 0.22vw, 5px);
    margin-bottom: 0.4rem;
  }
  i {
    height: clamp(0.55rem, 1.05vw, 1rem);
    border-radius: 23%;
    background: var(--line);
  }
  i[data-level='1'] {
    background: color-mix(in srgb, var(--accent) 25%, var(--control));
  }
  i[data-level='2'] {
    background: color-mix(in srgb, var(--accent) 50%, var(--control));
  }
  i[data-level='3'] {
    background: color-mix(in srgb, var(--accent) 75%, var(--control));
  }
  i[data-level='4'] {
    background: var(--accent);
  }
  .calendar i:hover {
    outline: 1px solid var(--fg);
  }
  .legend {
    justify-content: end;
    gap: 0.28rem;
  }
  .legend i {
    width: 0.75rem;
    height: 0.75rem;
  }
  small {
    color: var(--muted);
    font-size: 0.9rem;
  }
  section > small {
    display: block;
    margin-top: 0.7rem;
  }
  @media (max-width: 830px) {
    .calendar small:nth-child(even) {
      visibility: hidden;
    }
  }
</style>
