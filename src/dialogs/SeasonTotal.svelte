<script lang="ts">
  import { change } from '../commands/episodes'
  import { seasonName } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  const m = dialogs.media!
  // La temporada que se está viendo en la ficha, no la del episodio en curso.
  const season = router.selected ? router.season : m.season
  let total = $state(library.totalOf(m.title, season) || undefined)
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    change(m.id, { action: 'total', season, total: total ?? 0 })
  }}
>
  <p>{m.title} · {seasonName(season)}</p>
  <label>
    Episodios en total<input
      type="number"
      min="0"
      max="9999"
      placeholder="Sin indicar"
      bind:value={total}
    />
  </label>
  <p>Sirve para saber cuántos te faltan. Déjalo vacío si no lo sabes.</p>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" type="submit">Guardar</button>
  </div>
</form>
