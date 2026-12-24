<script lang="ts">
  import { ChevronRight, FolderOpen, FolderPlus, Upload } from '@lucide/svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { demoArt } from '../lib/example'
  import { preferences } from '../state/preferences.svelte'
</script>

<div class="welcome banner">
  <img class="feature welcome-art" alt="" src={preferences.light ? demoArt.day : demoArt.banner} />
  <div class="copy">
    <img class="mark" src="/candy.svg" alt="" />
    <h1>Tu biblioteca<br />empieza aquí</h1>
    <div class="actions">
      <button class="btn primary" onclick={chooseFile}><FolderOpen />Abrir archivo</button><button
        class="btn outline"
        onclick={addFolder}
      >
        <FolderPlus />Añadir carpeta
      </button>
    </div>
    <p class="drop"><Upload size={18} />O arrastra tus vídeos aquí</p>
    <button class="explore" onclick={toggleExample}>
      Ver biblioteca de ejemplo <ChevronRight size={16} />
    </button>
  </div>
</div>
