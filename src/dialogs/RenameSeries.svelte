<script lang="ts">
  import { rename } from '../commands/episodes'
  import { key } from '../lib/titles'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  const m = dialogs.media!
  let title = $state(m.title)
  let other = $derived(
    library.series.find((s) => s.title !== m.title && key(title) && key(s.title) === key(title)),
  )
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    rename(m, other?.title ?? title.trim())
  }}
>
  <label>Nombre<input required maxlength={120} bind:value={title} /></label>
  <p>
    {#if other}Ya tienes «{other.title}». Las dos series se unirán en una sola, con el progreso de ambas.
    {:else}Los episodios que lleguen con el nombre anterior también aparecerán aquí. Los archivos no
      cambian.{/if}
  </p>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" type="submit" disabled={!title.trim() || title.trim() === m.title}>
      {other ? 'Unir series' : 'Guardar cambios'}
    </button>
  </div>
</form>
