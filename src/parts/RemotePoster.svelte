<script lang="ts">
  import { hueOf } from '../lib/artwork'
  import { fadeImage } from './fadeImage'

  let { title, sources }: { title: string; sources: (string | null | undefined)[] } = $props()
  let failed = $state<string[]>([])
  let src = $derived(sources.find((url) => url && !failed.includes(url)))
  let landscape = $state('')
</script>

{#if src}
  {#if landscape === src}
    <span class="backdrop">
      <img {src} alt="" referrerpolicy="no-referrer" draggable="false" />
    </span>
  {/if}
  <img
    class={{ wide: landscape === src }}
    {src}
    alt=""
    {@attach fadeImage(src)}
    loading="lazy"
    decoding="async"
    referrerpolicy="no-referrer"
    draggable="false"
    onload={(event) => {
      const img = event.currentTarget as HTMLImageElement
      landscape = img.naturalWidth >= img.naturalHeight ? img.getAttribute('src')! : ''
    }}
    onerror={({ currentTarget: img }) => failed.push(img.getAttribute('src')!)}
  />
{:else}
  <span class="sky" style:--hue={hueOf(title)}
    ><span class="moon"></span><span class="ridge"></span></span
  >
{/if}

<style>
  .wide {
    object-fit: contain;
  }
  .backdrop {
    position: absolute;
    inset: 0;
    z-index: -1;
  }
  .backdrop img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    transform: scale(1.2);
    filter: blur(1.2rem) brightness(0.65);
  }
</style>
