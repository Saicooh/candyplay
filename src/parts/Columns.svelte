<script lang="ts">
  import { t } from '../lib/i18n'
  import type { Bar } from '../lib/stats'
  let { title, bars, numbered = false }: { title: string; bars: Bar[]; numbered?: boolean } = $props()
  let hovered = $state<number>()
  let peak = $derived(bars.reduce((best, bar) => (bar.n > best.n ? bar : best)))
  let shown = $derived(bars.find((b) => b.value === hovered) ?? peak)
  let every = $derived(bars.length > 24 ? 10 : 5)
  const labelled = (value: number) => numbered || bars.length < 9 || value % every === 0
</script>

<section>
  <h3>{title}</h3>
  <p><b>{shown.value}</b>{t('lists.count', { n: shown.n })}</p>
  <ul class={{ numbered }} onpointerleave={() => (hovered = undefined)}>
    {#each bars as { value, n } (value)}
      <li
        class={{ peak: value === shown.value }}
        aria-label={`${value}: ${t('lists.count', { n })}`}
        onpointerenter={() => (hovered = value)}
      >
        <span class="column">
          {#if numbered && n}<small>{n}</small>{/if}
          <i style:height={(100 * n) / peak.n + '%'}></i>
        </span>
        <span class="tick">{labelled(value) ? value : ''}</span>
      </li>
    {/each}
  </ul>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
  }
  p {
    margin-top: 0.3rem;
    font-size: 0.94rem;
  }
  p b {
    margin-right: 0.55rem;
    color: var(--fg);
    font-weight: 600;
  }
  ul {
    flex: 1;
    display: flex;
    min-height: 13rem;
    margin: 1.1rem 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .column {
    flex: 1;
    width: 100%;
    max-width: 1.5rem;
    display: flex;
    flex-direction: column;
    justify-content: end;
    align-items: center;
    padding: 1.4rem 1px 0;
  }
  /* The top padding leaves room for the number above the tallest column. */
  i {
    width: 100%;
    flex: none;
    border-radius: 0.25rem 0.25rem 0 0;
    background: var(--pink-line, var(--pink));
    opacity: 0.42;
    transition: opacity 0.15s;
  }
  .peak i {
    opacity: 1;
  }
  small {
    margin: -1.4rem 0 0.2rem;
    font-size: 0.8rem;
    line-height: 1.2rem;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .peak small {
    color: var(--fg);
    font-weight: 600;
  }
  .tick {
    width: 100%;
    height: 1.7rem;
    border-top: 1px solid var(--line);
    padding-top: 0.4rem;
    display: flex;
    justify-content: center;
    font-size: 0.82rem;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
</style>
