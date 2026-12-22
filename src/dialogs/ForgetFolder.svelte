<script lang="ts">
  import { forget } from '../commands/folders.svelte'
  import { basename } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<p>
  Se quitarán los episodios de {basename(dialogs.folder!.path)} y su progreso de Candyplay. Tus archivos se
  conservarán en el disco.
</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>Cancelar</button><button
    class="btn primary"
    onclick={() => forget(dialogs.folder!.id)}
  >
    Quitar carpeta
  </button>
</div>
