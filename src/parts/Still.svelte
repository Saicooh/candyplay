<script lang="ts">
  import { EyeOff, FileVideo } from '@lucide/svelte'
  import Artwork from './Artwork.svelte'
  import type { Media } from '../lib/types'
  let { m, hidden = false, cover = false }: { m: Media; hidden?: boolean; cover?: boolean } = $props()
  let frame = $derived(
    m.id < 0 && m.title === 'Frieren'
      ? { 6: '/art/ep35_8.jpg', 7: '/art/ep35_2.jpg' }[m.episode]
      : undefined,
  )
</script>

<div class="thumb">
  {#if hidden}<EyeOff />{:else if frame}<img src={frame} alt="" />{:else if cover}<Artwork
      item={m}
    />{:else}<FileVideo />{/if}
</div>
