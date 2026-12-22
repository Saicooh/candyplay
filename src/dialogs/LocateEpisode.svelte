<script lang="ts">
  import { CheckCircle2, ChevronRight, File, FolderOpen, FolderSearch } from '@lucide/svelte'
  import { identify, relink } from '../commands/episodes'
  import { basename, clock, dirname } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  let m = $derived(dialogs.media!)
  /** Un archivo sin identificar con el mismo número puede ser el que falta. */
  let candidate = $derived(
    library.db.items.find(
      (u) => u.unsure && !library.unavailable(u) && u.season === m.season && u.episode === m.episode,
    ),
  )
</script>

{#if candidate}
  <b class="caption">Encontramos un posible archivo</b>
  <div class="candidate">
    <File />
    <div class="grow">
      <h3>{basename(candidate.path)}</h3>
      <p>{dirname(candidate.path)}{candidate.duration ? ' · ' + clock(candidate.duration) : ''}</p>
    </div>
    <CheckCircle2 />
  </div>
  <button class="explore" onclick={() => relink(m)}>
    <FolderOpen />Elegir otro archivo
  </button>
  <div class="actions end">
    <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" onclick={() => identify(candidate, m)}>
      <ChevronRight />Revisar vínculo
    </button>
  </div>
{:else}
  <p>Selecciona el archivo de este episodio para recuperar el enlace sin perder el progreso.</p>
  <p>{m.path}</p>
  <div class="actions end">
    <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" onclick={() => relink(m)}>
      <FolderSearch />Elegir archivo
    </button>
  </div>
{/if}
