<script lang="ts">
  import { Captions, LoaderCircle, Plus, Volume2 } from '@lucide/svelte'
  import { addSubtitle, applyTracks } from '../commands/episodes'
  import { chosen, pick, trackLabel, trackNote } from '../lib/tracks'
  import { dialogs } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  let m = $derived(dialogs.media!)
  let choice = $derived(library.choiceOf(m))
  let prefs = $derived(preferences.saved)
  let tracks = $derived(files.of(m)?.tracks ?? [])
  let audio = $derived(tracks.filter((t) => t.type === 'audio'))
  let subs = $derived(tracks.filter((t) => t.type === 'sub'))
  let added = $state(false)
  // Al añadir un archivo la lista cambia y la selección se vuelve a calcular.
  let audioId = $derived(pick(tracks, 'audio', choice.audio, prefs.audio)?.id ?? 0)
  let subId = $derived(
    (added ? subs.filter((t) => t.external).at(-1)?.id : undefined) ??
      pick(tracks, 'sub', choice.sub, prefs.subs)?.id ??
      0,
  )
  let series = $state(true)
  function apply() {
    const a = audio.find((t) => t.id === audioId)
    const s = subs.find((t) => t.id === subId)
    applyTracks(
      m,
      { ...choice, ...(a ? { audio: chosen(a) } : {}), sub: s ? chosen(s) : { off: true } },
      series,
    )
  }
</script>

{#if files.reading === m.id}
  <p class="loading"><LoaderCircle />Leyendo las pistas del archivo…</p>
{:else if !tracks.length}
  <p>
    No se pudieron leer las pistas de este episodio. Se elegirán según tus preferencias al reproducirlo.
  </p>
  <div class="actions end"><button class="btn" onclick={dialogs.close}>Cerrar</button></div>
{:else}
  <div class="tracks">
    <fieldset>
      <legend><Volume2 />Audio</legend>
      {#each audio as t (t.id)}
        <label>
          <input type="radio" name="audio" value={t.id} bind:group={audioId} /><span>
            {trackLabel(t)}<small>{trackNote(t)}</small>
          </span>
        </label>
      {:else}<p>Este vídeo no tiene audio.</p>{/each}
    </fieldset>
    <fieldset>
      <legend><Captions />Subtítulos</legend>
      {#each subs as t (t.id)}
        <label>
          <input type="radio" name="sub" value={t.id} bind:group={subId} /><span>
            {trackLabel(t)}<small>{trackNote(t)}</small>
          </span>
        </label>
      {/each}
      <label>
        <input type="radio" name="sub" value={0} bind:group={subId} /><span>Desactivados</span>
      </label>
      <button
        class="add"
        onclick={() => {
          added = true
          addSubtitle(m)
        }}
      >
        <Plus />Añadir archivo externo
      </button>
    </fieldset>
  </div>
  <div class="actions end">
    <label class="check">
      <input type="checkbox" class="tick" bind:checked={series} />Recordar para esta serie
    </label>
    <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" onclick={apply}>Aplicar</button>
  </div>
{/if}
