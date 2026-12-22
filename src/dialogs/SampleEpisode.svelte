<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { chooseFile } from '../commands/open'
</script>

<p>
  Esta biblioteca muestra las portadas y el progreso del ejemplo. Para reproducir un episodio, abre un
  vídeo de tu equipo.
</p>
<button class="btn primary" onclick={chooseFile}><FolderOpen />Abrir archivo</button>
