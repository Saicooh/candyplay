<script lang="ts">
  import { ChevronRight, FolderOpen, FolderPlus, Upload } from '@lucide/svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { preferences } from '../state/preferences.svelte'
</script>

<div class="welcome banner">
  <img class="feature frieren" alt="" src={preferences.light ? '/art/art4.jpg' : '/art/art3.jpg'} />
  <div class="copy">
    <img class="mark" src="/candy.svg" alt="" />
    <h1>Tu biblioteca<br />empieza aquí</h1>
    <p>Abre un episodio o añade una carpeta<br />para tener tus series a mano.</p>
    <div class="actions">
      <button class="btn primary" onclick={chooseFile}><FolderOpen />Abrir archivo</button><button
        class="btn outline"
        onclick={addFolder}
      >
        <FolderPlus />Añadir carpeta
      </button>
    </div>
    <p class="drop"><Upload size={18} />También puedes soltar un vídeo en esta ventana.</p>
    <button class="explore" onclick={toggleExample}>
      Explorar biblioteca de ejemplo <ChevronRight size={16} />
    </button>
  </div>
</div>
