<script lang="ts">
  import { correct } from '../commands/episodes'
  import { place, seasonName } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  const m = dialogs.media!
  const total = m.unsure ? 0 : library.totalOf(m.title, m.season)
  /** El número cuenta desde el principio de la serie, no de la temporada. */
  const beyond = total && m.episode > total ? m.episode - total : 0
  let title = $state(m.unsure ? '' : m.title)
  let season = $state(m.season)
  let episode = $state(m.episode)
  let following = $state(false)
  let moved = $derived(season !== m.season || episode !== m.episode)
  let later = $derived(
    library.ownerOf(m)?.items.filter((e) => e.season === m.season && e.episode > m.episode).length ?? 0,
  )
  function suggest() {
    season = m.season + 1
    episode = beyond
    following = true
  }
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    correct(m, title.trim(), season, episode, moved && following)
  }}
>
  <label>Serie<input required maxlength={120} bind:value={title} /></label>
  <label>Temporada<input required type="number" min="0" max="999" bind:value={season} /></label>
  <label>Episodio<input required type="number" min="0" max="99999" bind:value={episode} /></label>
  {#if beyond && !moved}
    <p class="suggestion">
      La {seasonName(m.season).toLowerCase()} tiene {total} episodios.
      <button type="button" class="btn outline" onclick={suggest}>
        Usar {place({ ...m, season: m.season + 1, episode: beyond }).toLowerCase()}
      </button>
    </p>
  {/if}
  {#if !m.unsure && moved}
    <label class="check">
      <input type="checkbox" class="tick" bind:checked={following} />
      <span>
        Aplicar también a los siguientes<small>
          {later ? `Cambiarán ${later} más y ` : ''}los que lleguen después seguirán la misma numeración.
        </small>
      </span>
    </label>
  {/if}
  <p>Usa la temporada 0 para los especiales. El nombre del archivo no cambia.</p>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" type="submit">Guardar cambios</button>
  </div>
</form>
