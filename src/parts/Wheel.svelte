<script lang="ts">
  import type { Media } from '../lib/types'
  import Artwork from './Artwork.svelte'
  let {
    options,
    angle = 0,
    picked,
    numbered = false,
    wheel = $bindable(),
  }: {
    options: Media[]
    angle?: number
    picked?: Media
    numbered?: boolean
    wheel?: HTMLDivElement
  } = $props()
  let size = $derived(360 / (options.length || 1))
</script>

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
        data-number={numbered && options.length > 1 ? i + 1 : undefined}
      >
        <div class="poster"><Artwork item={m} /></div>
      </div>
    {/each}
  </div>
  {#if options.length > 1}<div class="hub"><img src="/candy.svg" alt="" /></div>{/if}
</div>

<style>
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
</style>
