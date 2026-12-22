<script lang="ts">
  import { change } from '../commands/episodes'
  import { basename } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>
  {#if m.variants}Se quitará {basename(m.path)}. El episodio seguirá en la biblioteca con {m.variants
      .length > 2
      ? 'sus otras versiones'
      : 'su otra versión'}.
  {:else}Se quitará {m.unsure ? basename(m.path) : 'este episodio'} y su progreso de la biblioteca.{/if}
  El archivo seguirá en tu equipo.
</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
  <button class="btn primary" onclick={() => change(m.id, { action: 'remove' })}>
    Quitar de la biblioteca
  </button>
</div>
