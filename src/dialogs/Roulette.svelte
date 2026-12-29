<script lang="ts">
  import { Dices, Play, RotateCw } from '@lucide/svelte'
  import { onDestroy, tick, untrack } from 'svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { t } from '../lib/i18n'
  import { tag } from '../lib/format'
  import { candidates, draw } from '../lib/lists'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import Wheel from '../parts/Wheel.svelte'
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
    <Wheel bind:wheel {options} {angle} {picked} numbered={!picked && !spinning} />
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
  .poster :global(.no-art strong) {
    display: none;
  }
  .poster :global(.no-art strong) {
    display: none;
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
