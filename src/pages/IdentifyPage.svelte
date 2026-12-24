<script lang="ts">
  import { onDestroy } from 'svelte'
  import { ArrowLeft, File, Search, CheckCircle2, Info, Link, Plus } from '@lucide/svelte'
  import { link } from '../commands/episodes'
  import { basename, clock, dirname, plural, seasonName } from '../lib/format'
  import { find } from '../lib/series'
  import { key } from '../lib/titles'
  import { trackLabel } from '../lib/tracks'
  import type { Media, Series } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  let { m: file, as }: { m: Media; as?: Media } = $props()
  // La duración y las pistas pueden llegar después de abrir la pantalla.
  let m = $derived(library.find(file.id) ?? file)
  let all = $derived(library.series)
  const cancel = () => (router.identifying = undefined)
  // svelte-ignore state_referenced_locally
  const start = as ?? m
  // svelte-ignore state_referenced_locally
  const waiting = all.filter((s) =>
    s.items.some((e) => e.missing && e.season === start.season && e.episode === start.episode),
  )
  // Si solo una serie espera este episodio, es la propuesta más probable.
  // svelte-ignore state_referenced_locally
  const known = as || !m.unsure ? start.title : waiting.length === 1 ? waiting[0].title : ''
  // Una búsqueda en la cabecera puede interrumpir la identificación del archivo.
  // svelte-ignore state_referenced_locally
  const editing = router.identifying!
  let query = $state(editing.draft?.query ?? known)
  let title = $state(editing.draft?.title ?? known)
  let season = $state(editing.draft?.season ?? start.season)
  let episode = $state(editing.draft?.episode ?? start.episode)
  onDestroy(() => {
    editing.draft = { query, title, season, episode }
  })
  let info = $derived(files.of(m))
  let audio = $derived(info?.tracks.filter((t) => t.type === 'audio') ?? [])
  let exact = $derived(all.find((s) => key(s.title) === key(query)))
  let options = $derived.by(() => {
    const matches = query.trim() ? find(all, [], query).series : all
    return exact ? [exact, ...matches.filter((s) => s !== exact).slice(0, 3)] : matches.slice(0, 4)
  })
  function note(s: Series) {
    const seasons = new Set(s.items.map((e) => e.season).filter(Boolean)).size
    const total = plural(seasons || 1, 'temporada') + ' · '
    if (!s.items.some((e) => e.season === season)) {
      return total + (season ? `Sin temporada ${season}` : 'Sin especiales')
    }
    const at = s.items.find((e) => e.season === season && e.episode === episode && e.id !== m.id)
    const where = `el ${season ? 'episodio' : 'especial'} ${episode}${season ? ' de la temporada ' + season : ''}`
    return total + (!at || at.missing ? 'Falta ' : 'Ya tiene ') + where
  }
</script>

<button class="back" onclick={cancel}><ArrowLeft />{router.active?.title ?? 'Carpetas'}</button>
<h1>Identificar archivo</h1>
<div class="settings-layout identify">
  <section>
    <div class="file-card"><File /><b>{basename(m.path)}</b></div>
    <h3>{m.path.startsWith('\\\\') ? 'Archivo en red' : 'Archivo local'}</h3>
    <p>{dirname(m.path)}</p>
    <hr />
    <div class="field">Duración<b>{m.duration ? clock(m.duration) : 'Desconocida'}</b></div>
    {#if info?.height}<div class="field">Resolución<b>{info.height}p</b></div>{/if}
    {#if audio.length}<div class="field">Audio<b>{audio.map(trackLabel).join(', ')}</b></div>{/if}
  </section>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      if (title.trim()) link(title.trim(), season, episode)
    }}
  >
    <h2>Elegir serie</h2>
    <div class="finder">
      <Search size={18} /><input
        aria-label="Nombre de la serie"
        placeholder="Nombre de la serie"
        bind:value={query}
        oninput={(event) => {
          const typed = key(event.currentTarget.value)
          title = typed ? all.find((s) => key(s.title) === typed)?.title ?? '' : ''
        }}
      />
    </div>
    <div class="options" role="radiogroup" aria-label="Serie">
      {#each options as s (s.title)}
        <button
          type="button"
          role="radio"
          aria-checked={title === s.title}
          onclick={() => (title = s.title)}
        >
          <div class="poster"><Artwork item={s.current} /></div>
          <span><b>{s.title}</b><small>{note(s)}</small></span>
          {#if title === s.title}<CheckCircle2 />{/if}
        </button>
      {/each}
      {#if query.trim() && !exact}
        <button
          type="button"
          role="radio"
          aria-checked={title === query.trim()}
          onclick={() => (title = query.trim())}
        >
          <Plus /><span>
            <b>Crear la serie «{query.trim()}»</b>
          </span>
          {#if title === query.trim()}<CheckCircle2 />{/if}
        </button>
      {/if}
    </div>
    <div class="pair">
      <label>Temporada<input required type="number" min="0" max="999" bind:value={season} /></label>
      <label>Episodio<input required type="number" min="0" max="99999" bind:value={episode} /></label>
    </div>
    <p class="keys-note">
      <Info size={17} />El archivo no cambia.{season === 0
        ? ` La temporada 0 aparece como ${seasonName(0)}.`
        : ''}
    </p>
    <div class="actions">
      <button type="button" class="btn plain" onclick={cancel}>Cancelar</button>
      <button class="btn primary" type="submit" disabled={!title.trim()}>
        <Link />Vincular episodio
      </button>
    </div>
  </form>
</div>
