<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte'
  import type { Snippet } from 'svelte'
  import { t } from '../lib/i18n'
  import { menu } from '../state/dialogs.svelte'
  let {
    title,
    action,
    open,
    wide = false,
    busy = false,
    children,
  }: {
    title: string
    action: string
    open: () => void
    wide?: boolean
    busy?: boolean
    children: Snippet
  } = $props()
  let track: HTMLDivElement
  let prev = $state(false),
    next = $state(false)
  function measure() {
    prev = track.scrollLeft > 2
    next = track.scrollLeft + track.clientWidth < track.scrollWidth - 2
  }
  $effect(() => {
    const resize = new ResizeObserver(measure)
    resize.observe(track)
    const changed = new MutationObserver(measure)
    changed.observe(track, { childList: true })
    return () => {
      resize.disconnect()
      changed.disconnect()
    }
  })
  function move(dir: number) {
    track.scrollBy({
      left: dir * track.clientWidth,
      behavior: matchMedia('(prefers-reduced-motion:reduce)').matches ? 'instant' : 'smooth',
    })
  }
  function step(e: KeyboardEvent) {
    if (!['ArrowRight', 'ArrowLeft'].includes(e.key)) return
    const cards = [...track.querySelectorAll<HTMLButtonElement>('button.card')]
    const at = cards.indexOf(e.target as HTMLButtonElement)
    if (at < 0) return
    e.preventDefault()
    cards[at + (e.key === 'ArrowRight' ? 1 : -1)]?.focus()
  }
</script>

<section aria-label={title}>
  <div class="top">
    <h2>{title}</h2>
    <button class="link" onclick={open}>{action}<ChevronRight size={17} /></button>
    {#if !busy && (prev || next)}
      <button class="icon" aria-label={t('discovery.previous')} disabled={!prev} onclick={() => move(-1)}
        ><ChevronLeft /></button
      >
      <button class="icon" aria-label={t('discovery.next')} disabled={!next} onclick={() => move(1)}
        ><ChevronRight /></button
      >
    {/if}
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={['track', { wide }]}
    aria-busy={busy}
    bind:this={track}
    onscroll={() => {
      measure()
      menu.close()
    }}
    onkeydown={step}
  >
    {@render children()}
  </div>
</section>

<style>
  section {
    margin-top: 1.55rem;
  }
  .top {
    display: flex;
    align-items: center;
    min-height: 2.5rem;
    margin-bottom: 0.95rem;
    gap: 0.25rem;
  }
  h2 {
    font-size: 1.55rem;
    letter-spacing: -0.035em;
  }
  .link {
    margin-left: auto;
    font-size: 0.94rem;
    gap: 0.25rem;
    color: var(--secondary);
    font-weight: 600;
  }
  .link:hover {
    color: var(--accent);
  }
  .link:has(+ button) {
    margin-right: 0.75rem;
  }
  .icon {
    width: 2.1rem;
    height: 2.1rem;
    background: var(--control);
    border-radius: 50%;
  }
  .icon:hover:enabled {
    background: var(--hover);
  }
  .track {
    --count: 7;
    --edge: 0.42rem;
    margin: calc(-1 * var(--edge));
    padding: var(--edge);
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: calc((100% + var(--gap)) / var(--count) - var(--gap));
    align-items: start;
    gap: var(--gap);
    overflow: auto hidden;
    scrollbar-width: none;
    scroll-snap-type: x mandatory;
    scroll-padding-inline: var(--edge);
  }
  .track.wide {
    --count: 4;
  }
  .track[aria-busy='true'] {
    overflow: hidden;
  }
  .track > :global(*) {
    scroll-snap-align: start;
    min-width: 0;
  }
  @media (max-width: 1200px) {
    .track {
      --count: 6;
    }
    .track.wide {
      --count: 3;
    }
  }
  @media (max-width: 990px) {
    .track {
      --count: 5;
    }
  }
  @media (max-width: 810px) {
    .track {
      --count: 4;
    }
    .track.wide {
      --count: 2;
    }
  }
</style>
