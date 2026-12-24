<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { chooseFile } from '../commands/open'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<p>El ejemplo no incluye vídeos. Puedes abrir uno de tu equipo.</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>Seguir explorando</button>
  <button class="btn primary" onclick={chooseFile}><FolderOpen />Abrir archivo</button>
</div>
