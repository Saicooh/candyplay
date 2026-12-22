<script lang="ts">
  import { FolderOpen, RotateCcw, Play, RefreshCw } from '@lucide/svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { library } from '../state/library.svelte'
  let { m }: { m: Media } = $props()
  let lost = $derived(library.unavailable(m))
</script>

<button
  class={['btn outline play', { primary: started(m) && !m.watched && !lost }]}
  data-media={m.id}
  onclick={() => playOrLocate(m)}
>
  {#if library.offline(m)}<RefreshCw />Reintentar{:else if lost}<FolderOpen
    />Localizar{:else if m.watched}<RotateCcw />Volver a ver{:else}<Play
      fill="currentColor"
    />{m.position ? 'Continuar' : 'Reproducir'}{/if}
</button>
