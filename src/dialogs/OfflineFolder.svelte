<script lang="ts">
  import { FolderOpen, RefreshCw } from '@lucide/svelte'
  import { refresh, relocate } from '../commands/folders.svelte'
  import { basename } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  let f = $derived(library.db.folders.find((f) => f.id === dialogs.media?.folder))
</script>

<p>La carpeta {f ? basename(f.path) : ''} no está disponible. Tu progreso sigue guardado.</p>
<p>{f?.path}</p>
<div class="actions end">
  <button class="btn" onclick={() => f && relocate(f.id)}><FolderOpen />Cambiar ubicación</button>
  <button
    class="btn primary"
    onclick={() => {
      dialogs.close()
      if (f) refresh(f.id)
    }}
  >
    <RefreshCw />Reintentar
  </button>
</div>
