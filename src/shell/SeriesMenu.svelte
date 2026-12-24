<script lang="ts">
  import { AudioLines, Hash, Image, ImageOff, Pause, Pencil, Play, ScanSearch } from '@lucide/svelte'
  import { change, setCover } from '../commands/episodes'
  import type { Series } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import Popup from './Popup.svelte'
  let { s }: { s: Series } = $props()
  let m = $derived(s.current)
  let paused = $derived(s.status === 'Pausadas')
</script>

<Popup title={s.title}>
  {#if m.id > 0}
    <button role="menuitem" onclick={() => dialogs.show('Ficha e imágenes', { m })}>
      <ScanSearch />Ficha e imágenes
    </button>
  {/if}
  {#if s.status !== 'Terminadas'}
    <button role="menuitem" onclick={() => change(m.id, { action: 'pause', on: !paused })}>
      {#if paused}<Play />Retomar la serie{:else}<Pause />Poner en pausa{/if}
    </button>
  {/if}
  <button role="menuitem" onclick={() => dialogs.show('Episodios de la temporada', { m })}>
    <Hash />Episodios de la temporada
  </button>
  <button role="menuitem" onclick={() => dialogs.show('Introducción y créditos', { m })}>
    <AudioLines />Introducción y créditos
  </button>
  <button role="menuitem" onclick={() => setCover(m)}><Image />Elegir portada</button>
  {#if library.coverOf(s.title)}
    <button role="menuitem" onclick={() => setCover(m, true)}><ImageOff />Quitar portada elegida</button>
  {/if}
  <button role="menuitem" class="calm" onclick={() => dialogs.show('Cambiar nombre', { m })}>
    <Pencil />Cambiar nombre
  </button>
</Popup>
