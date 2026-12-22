<script lang="ts">
  import { ChevronDown, ChevronUp, Play, X } from '@lucide/svelte'
  import { playQueue } from '../commands/playback.svelte'
  import { place, plural } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { queue } from '../state/queue.svelte'
  let list = $derived(queue.items)
</script>

{#if list.length}
  <p>{plural(list.length, 'episodio')}. Se vacía al cerrar Candyplay.</p>
  <ol class="list">
    {#each list as m, i (m.id)}
      <li>
        <span class="number">{i + 1}</span>
        <div class="grow">
          <h3>{m.title}</h3>
          <p>{place(m)}</p>
        </div>
        <button
          class="icon"
          disabled={!i}
          aria-label={'Subir ' + m.title}
          onclick={() => queue.move(i, -1)}
        >
          <ChevronUp />
        </button>
        <button
          class="icon"
          disabled={i === list.length - 1}
          aria-label={'Bajar ' + m.title}
          onclick={() => queue.move(i, 1)}
        >
          <ChevronDown />
        </button>
        <button class="icon" aria-label={'Quitar ' + m.title} onclick={() => queue.remove(m.id)}>
          <X />
        </button>
      </li>
    {/each}
  </ol>
  <div class="actions end">
    <button class="btn plain first" onclick={queue.clear}>Vaciar la cola</button>
    <button class="btn plain" onclick={dialogs.close}>Cerrar</button>
    <button class="btn primary" onclick={playQueue}>
      <Play size={18} fill="currentColor" />Reproducir
    </button>
  </div>
{:else}
  <p>La cola está vacía. Añade episodios desde su menú, o suelta vídeos sobre el reproductor.</p>
  <div class="actions end"><button class="btn primary" onclick={dialogs.close}>Cerrar</button></div>
{/if}
