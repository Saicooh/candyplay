<script lang="ts">
  import { Dices, Play, RotateCw } from '@lucide/svelte'
  import { onDestroy, tick, untrack } from 'svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { t } from '../lib/i18n'
  import { tag } from '../lib/format'
  import { candidates, draw } from '../lib/lists'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import { library } from '../state/library.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { router } from '../state/router.svelte'

  const pending = () => candidates(library.visible, library.unavailable, 'pending')
  let mode = $state<'pending' | 'watching' | 'all'>(
    untrack(() => (pending().length ? 'pending' : 'all')),
  )
  let pool = $derived(candidates(library.visible, library.unavailable, mode))
  let round = $state(0)
  function sample(items: Media[], _round: number) {
    return draw(items)
  }
  let options = $derived(sample(pool, round))
  let angle = $state(0)
  let spinning = $state(false)
  let picked = $state.raw<Media>()
  let wheel = $state<HTMLDivElement>()
  let animation: Animation | undefined
  let size = $derived(360 / (options.length || 1))
  function clear() {
    angle = 0
    picked = undefined
  }
  async function spin() {
    if (spinning || !pool.length) return
    spinning = true
    if (picked && pool.length > 8) {
      round++
      angle = 0
    }
    picked = undefined
    await tick()
    if (!wheel?.isConnected || !options.length) {
      spinning = false
      return
    }
    const at = Math.floor(Math.random() * options.length)
    const winner = options[at]
    const target = angle + 360 * 4 + ((360 - ((angle + at * size) % 360)) % 360)
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches && options.length > 1) {
      animation = wheel.animate(
        [{ transform: 'rotate(' + angle + 'deg)' }, { transform: 'rotate(' + target + 'deg)' }],
        {
          duration: 2850,
          easing: 'cubic-bezier(.14,.66,.14,1)',
        },
      )
      try {
        await animation.finished
      } catch {
        return
      }
    }
    angle = target % 360
    if (options[at] === winner) picked = winner
    spinning = false
  }
  onDestroy(() => animation?.cancel())
  function open(m: Media) {
    const series = library.ownerOf(m)
    if (!series) return
    dialogs.close()
    router.open(series, m)
  }
</script>

<div class="choices">
  <select aria-label={t('library.show')} bind:value={mode} disabled={spinning} onchange={clear}>
    <option value="pending">{t('filters.pending')}</option>
    <option value="watching">{t('filters.watching')}</option>
    <option value="all">{t('dialogs.roulette.all')}</option>
  </select>
  <span>{t('lists.count', { n: pool.length })}</span>
</div>
{#if options.length}
  <div class="draw">
    <div class="rim" aria-hidden="true">
      <div
        bind:this={wheel}
        class="wheel"
        style:transform={'rotate(' + angle + 'deg)'}
        style:--arc={size + 'deg'}
      >
        {#each options as m, i (m.id)}
          <div
            class={['spoke', { dimmed: picked && picked !== m }]}
            style:--turn={size * i + 'deg'}
            data-number={picked || spinning || options.length === 1 ? undefined : i + 1}
          >
            <div class="poster"><Artwork item={m} /></div>
          </div>
        {/each}
      </div>
      {#if options.length > 1}<div class="hub"><img src="/candy.svg" alt="" /></div>{/if}
    </div>
    <div class="legend" aria-live="polite">
      {#if picked}
        <div class="result">
          <div class="poster"><Artwork item={picked} /></div>
          <button onclick={() => picked && open(picked)}><h3>{picked.title}</h3></button>
          <span>{tag(picked)}</span>
        </div>
      {:else}
        <h3>{t('dialogs.roulette.round')}</h3>
        {#each options as m, i (m.id)}
          <div class="slice-name">
            <b>{i + 1}</b><span title={m.title}>{m.title}</span>
          </div>
        {/each}
      {/if}
    </div>
  </div>
  <div class="actions">
    {#if picked && options.length === 1}
      <button class="btn" onclick={dialogs.close}>{t('common.close')}</button>
    {:else}
      <button class={['btn', { primary: !picked }]} disabled={spinning} onclick={spin}>
        {#if picked}<RotateCw size={18} />{t('dialogs.roulette.again')}{:else}<Dices />{t(
            spinning ? 'dialogs.roulette.spinning' : 'dialogs.roulette.spin',
          )}{/if}
      </button>
    {/if}
    {#if picked}<button class="btn primary" onclick={() => picked && playOrLocate(picked)}
        ><Play size={17} fill="currentColor" />{t(
          picked.position ? 'actions.resume' : 'actions.play',
        )}</button
      >{/if}
  </div>
{:else}
  <p>{t('dialogs.roulette.none')}</p>
{/if}

<style>
  .choices,
  .slice-name,
  .actions,
  .result {
    display: flex;
    align-items: center;
    gap: 0.8rem;
  }
  .choices {
    justify-content: space-between;
    flex-wrap: wrap;
    color: var(--secondary);
  }
  .draw {
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr);
    align-items: center;
    gap: 2rem;
    margin: 2.2rem 0 1.9rem;
  }
  .rim {
    aspect-ratio: 1;
    position: relative;
    border: 5px solid var(--panel);
    border-radius: 50%;
    box-shadow:
      0 0 0 2px var(--line),
      0 0.5rem 1.9rem #0002;
  }
  .rim:before {
    content: '';
    position: absolute;
    top: -0.9rem;
    left: 50%;
    z-index: 2;
    transform: translateX(-50%);
    border: 1rem solid transparent;
    border-top: 1.8rem solid var(--fg);
    filter: drop-shadow(0 2px 2px #0005);
  }
  .wheel,
  .spoke,
  .hub {
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }
  .wheel {
    overflow: hidden;
    --start: calc(var(--arc) / -2);
  }
  .wheel:has(.spoke + .spoke)::after {
    content: '';
    position: absolute;
    inset: 0;
    background: repeating-conic-gradient(
      from calc(var(--start) - 0.55deg),
      var(--panel) 0 1.1deg,
      transparent 1.1deg var(--arc)
    );
  }
  .spoke {
    transform: rotate(var(--turn));
    mask: conic-gradient(from var(--start), black var(--arc), transparent 0);
  }
  .spoke.dimmed {
    opacity: 0.48;
  }
  @media (prefers-reduced-motion: no-preference) {
    .spoke {
      transition: opacity 0.2s;
    }
  }
  .spoke .poster {
    /* Crop to the chord of the outer arc so each cover fills its entire slice. */
    width: calc(100% * sin(var(--arc) / 2) + 2px);
    height: 50%;
    margin-inline: auto;
    border-radius: 0;
    --focus: 32%;
  }
  .spoke:only-child .poster {
    width: 100%;
    height: 100%;
  }
  .spoke .poster::after {
    border: 0;
  }
  .spoke[data-number] .poster::after {
    background: linear-gradient(transparent 30%, #0009 68%, #000b);
  }
  .poster :global(.no-art strong) {
    display: none;
  }
  .spoke[data-number]::after {
    content: attr(data-number);
    position: absolute;
    left: 50%;
    top: 29%;
    transform: translate(-50%, -50%) rotate(calc(-1 * var(--turn)));
    color: white;
    text-shadow: 0 1px 3px #000;
    font-weight: 700;
  }
  .hub {
    inset: 38%;
    display: grid;
    place-items: center;
    background: var(--panel);
    box-shadow: 0 0 0 0.3rem #ffffff42;
  }
  .hub img {
    width: 75%;
  }
  .legend {
    display: grid;
    gap: 0.64rem;
    min-width: 0;
  }
  .slice-name {
    gap: 0.65rem;
    font-size: 0.96rem;
    color: var(--secondary);
    min-width: 0;
  }
  .slice-name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .slice-name b {
    flex: none;
    width: 1rem;
    color: var(--accent);
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .result {
    flex-direction: column;
    gap: 0.65rem;
    text-align: center;
    min-width: 0;
  }
  .result .poster {
    width: 8.3rem;
  }
  .result button {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .result h3 {
    font-size: 1.28rem;
  }
  .result span {
    color: var(--secondary);
  }
  .actions {
    justify-content: center;
  }
  @media (max-height: 580px) {
    .draw {
      margin-block: 1.2rem 1rem;
      grid-template-columns: minmax(0, min(43vh, 48%)) minmax(0, 1fr);
    }
    .legend {
      gap: 0.3rem;
    }
    .result .poster {
      width: 6.2rem;
    }
    .result h3 {
      font-size: 1.1rem;
    }
  }
  @media (max-width: 640px) {
    .draw {
      gap: 1.1rem;
    }
    .result .poster {
      width: min(6rem, 100%);
    }
    .result h3 {
      font-size: 1.08rem;
    }
  }
</style>
