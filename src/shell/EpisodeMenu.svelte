<script lang="ts">
  import {
    Captions,
    CheckCircle2,
    Eye,
    Files,
    FolderOpen,
    FolderSearch,
    HatGlasses,
    ListMinus,
    ListPlus,
    Pencil,
    Play,
    Search,
    TimerReset,
    Trash2,
  } from '@lucide/svelte'
  import { change, changeTracks, details, identify, locate, reveal } from '../commands/episodes'
  import { play } from '../commands/playback.svelte'
  import { basename, place, seen } from '../lib/format'
  import type { Media } from '../lib/types'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { queue } from '../state/queue.svelte'
  import { router } from '../state/router.svelte'
  import Popup from './Popup.svelte'
  let { m }: { m: Media } = $props()
  let lost = $derived(library.unavailable(m))
  let queued = $derived(queue.has(m))
  function toggleQueue() {
    if (queued) queue.remove(m.id)
    else queue.add(m)
    menu.close()
  }
</script>

<Popup title={m.unsure ? basename(m.path) : m.title + ' · ' + place(m)}>
  {#if !lost}
    <button role="menuitem" onclick={() => play(m, { restart: true })}>
      <Play />{m.position && !m.watched ? 'Reproducir desde el inicio' : 'Reproducir'}
    </button>
    {#if !m.unsure}
      <button role="menuitem" onclick={toggleQueue}>
        {#if queued}<ListMinus />Quitar de la cola{:else}<ListPlus />Añadir a la cola{/if}
      </button>
    {/if}
    <button role="menuitem" onclick={() => play(m, { hidden: true })}>
      <HatGlasses />Reproducir sin historial
    </button>
    {#if !m.unsure}
      {#if m.variants}
        <button role="menuitem" onclick={() => dialogs.show('Elegir versión', { m })}>
          <Files />Elegir versión
        </button>
      {/if}
      <button role="menuitem" onclick={() => changeTracks(m)}><Captions />Cambiar pistas</button>
      <button role="menuitem" onclick={() => details(m)}>
        <Eye />{router.hidden(m) ? 'Revelar detalles' : 'Ver detalles'}
      </button>
    {/if}
  {/if}
  {#if !m.unsure}
    <button role="menuitem" onclick={() => change(m.id, { action: m.watched ? 'reset' : 'watched' })}>
      <CheckCircle2 />{m.watched ? 'Marcar como pendiente' : 'Marcar como visto'}
    </button>
  {/if}
  {#if router.page === 'Historial' && seen(m)}
    <button role="menuitem" onclick={() => change(m.id, { action: 'unlist' })}>
      <TimerReset />Quitar del historial
    </button>
  {/if}
  {#if !lost}<button role="menuitem" onclick={() => reveal(m.id)}>
      <FolderOpen />Ver en carpeta
    </button>{/if}
  {#if m.unsure}
    <button role="menuitem" onclick={() => identify(m)}><Search />Identificar</button>
  {:else}
    <button role="menuitem" onclick={() => dialogs.show('Editar episodio', { m })}>
      <Pencil />Editar serie y número
    </button>
    <button role="menuitem" onclick={() => locate(m)}><FolderSearch />Localizar archivo</button>
  {/if}
  <button role="menuitem" onclick={() => dialogs.show('Quitar episodio', { m })}>
    <Trash2 />Quitar de la biblioteca
  </button>
</Popup>
