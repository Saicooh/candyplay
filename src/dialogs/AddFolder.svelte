<script lang="ts">
  import { CheckCircle2, Folder, FolderPlus, LoaderCircle, TriangleAlert } from '@lucide/svelte'
  import { adding, browse, confirmFolder, examine } from '../commands/folders.svelte'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<b class="caption">Ubicación</b>
<div class="location">
  <div class="finder">
    <Folder size={18} /><input readonly aria-label="Ubicación" value={adding.path} />
  </div>
  <button class="btn outline" onclick={browse}>Cambiar</button>
</div>
<label class="check">
  <input type="checkbox" class="tick" bind:checked={adding.deep} onchange={examine} />Incluir subcarpetas
</label>
<hr />
{#if adding.error}<p class="status offline"><TriangleAlert />{adding.error}</p>
{:else if adding.found}<p class="status"><CheckCircle2 />{adding.found}</p>
{:else}<p class="loading"><LoaderCircle />Buscando vídeos…</p>{/if}
{#if adding.note}<p>{adding.note}</p>{/if}
{#if adding.found}<p>Tus vídeos seguirán en su carpeta.</p>{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
  <button class="btn primary" disabled={!adding.found && !adding.note} onclick={confirmFolder}>
    <FolderPlus />Añadir carpeta
  </button>
</div>
