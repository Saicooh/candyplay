<script lang="ts">
  import { AudioLines, RotateCcw } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { filesOf, findMarks, stopListening } from '../commands/sound'
  import { clock, episodeName, plural, seasonName } from '../lib/format'
  import type { Marked } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'
  const m = dialogs.media!
  // La temporada que se está viendo en la ficha, no la del episodio en curso.
  const season = router.selected ? router.season : m.season
  let episodes = $derived(
    (library.ownerOf(m)?.items ?? []).filter((e) => e.season === season && !library.unavailable(e)),
  )
  let found = $state.raw<Map<number, Marked>>()
  let heard = $state.raw<[done: number, total: number]>()
  let running = $derived(!!heard)
  const count = (kind: 'intro' | 'ending') => episodes.filter((e) => found?.get(e.id)?.[kind]).length
  const span = (s?: [number, number] | null) => (s ? clock(s[0]) + ' – ' + clock(s[1]) : '—')
  async function search(again: boolean) {
    if (m.id < 0) {
      dialogs.close()
      notices.show('Las series del ejemplo no tienen vídeos que escuchar.')
      return
    }
    heard = [0, 0]
    found = await findMarks(episodes, again, (...now) => (heard = now))
    heard = undefined
    await tick()
    dialogs.element.querySelector<HTMLElement>('.actions .primary')?.focus()
  }
  $effect(() => {
    // Cerrar el diálogo detiene la búsqueda.
    const stop = () => running && stopListening()
    dialogs.element.addEventListener('close', stop)
    return () => dialogs.element.removeEventListener('close', stop)
  })
</script>

<p class="crumbs">{m.title} / {seasonName(season)}</p>
{#if heard}
  <p role="status">
    {heard[0] < heard[1] || !heard[1]
      ? `Escuchando ${heard[1] ? `${heard[0]} de ${plural(heard[1], 'archivo')}` : 'los episodios'}…`
      : 'Comparando…'}
  </p>
  <div class="bar wide"><i style:width={(100 * heard[0]) / (heard[1] || 1) + '%'}></i></div>
{:else if found}
  <p role="status">
    {#if count('intro') || count('ending')}
      Introducción en {count('intro')} de {plural(episodes.length, 'episodio')} y créditos en {count(
        'ending',
      )}. El reproductor ofrecerá saltarlos.
    {:else}No se repite ninguna canción en estos episodios.{/if}
  </p>
  <table>
    <thead><tr><th>Episodio</th><th>Introducción</th><th>Créditos</th></tr></thead>
    <tbody>
      {#each episodes as e (e.id)}
        {const marks = $derived(found.get(e.id))}
        <tr>
          <td>{episodeName(e)}</td>
          {#if marks?.failed}<td colspan="2">No se pudo leer el archivo</td>
          {:else}<td>{span(marks?.intro)}</td><td>{span(marks?.ending)}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
{:else if episodes.length > 1}
  <p>
    Compara el sonido de los episodios para encontrar las canciones que se repiten. Sirve cuando el
    archivo no trae capítulos. Tus marcas y los capítulos se siguen usando antes.
  </p>
  <p>
    Se leerán {plural(filesOf(episodes).length, 'archivo')} sin cambiar ninguno.
    {#if episodes.length === 2}Con solo dos episodios el resultado es menos seguro.{/if}
  </p>
{:else}
  <p>Hacen falta al menos dos episodios de la temporada para compararlos.</p>
{/if}
<div class="actions end">
  {#if found}
    <button class="btn plain" onclick={() => search(true)}><RotateCcw />Volver a buscar</button>
    <button class="btn primary" onclick={dialogs.close}>Listo</button>
  {:else}
    <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
    {#if episodes.length > 1}
      <button class="btn primary" disabled={running} onclick={() => search(false)}>
        <AudioLines />Buscar
      </button>
    {/if}
  {/if}
</div>
