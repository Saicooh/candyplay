<script lang="ts">
  import { onDestroy } from 'svelte'
  import { ArrowLeft, File, Search, CheckCircle2, Info, Link, Plus } from '@lucide/svelte'
  import { link } from '../commands/episodes'
  import { basename, clock, dirname, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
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
  let audio = $derived(info?.tracks.filter((track) => track.type === 'audio') ?? [])
  let q = $derived(key(query))
  let exact = $derived(library.titles.exact(q))
  let options = $derived.by(() => {
    const matches = q || !query.trim() ? library.titles.matching(q, 4) : []
    return exact ? [exact, ...matches.filter((s) => s !== exact).slice(0, 3)] : matches
  })
  function note(s: Series) {
    const seasons = new Set(s.items.map((e) => e.season).filter(Boolean)).size
    const total = t('counts.seasons', { n: seasons || 1 }) + ' · '
    if (!s.items.some((e) => e.season === season)) {
      return total + (season ? t('identify.noSeason', { season }) : t('identify.noSpecials'))
    }
    const at = s.items.find((e) => e.season === season && e.episode === episode && e.id !== m.id)
    const state = !at || at.missing ? 'missing' : 'present'
    // Al borrar el número, el campo queda vacío
    const place = { season, episode: episode ?? '' }
    return total + t(season ? `identify.episode.${state}` : `identify.special.${state}`, place)
  }
</script>

<button class="back" onclick={cancel}><ArrowLeft />{router.active?.title ?? t('places.folders')}</button>
<h1>{t('identify.title')}</h1>
<div class="settings-layout identify">
  <section>
    <div class="file-card"><File /><b>{basename(m.path)}</b></div>
    <h3>{m.path.startsWith('\\\\') ? t('identify.networkFile') : t('identify.localFile')}</h3>
    <p>{dirname(m.path)}</p>
    <hr />
    <div class="field">
      {t('identify.duration')}<b>{m.duration ? clock(m.duration) : t('identify.unknown')}</b>
    </div>
    {#if info?.height}<div class="field">{t('identify.resolution')}<b>{info.height}p</b></div>{/if}
    {#if audio.length}<div class="field">
        {t('identify.audio')}<b>{audio.map(trackLabel).join(', ')}</b>
      </div>{/if}
  </section>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      if (title.trim()) link(title.trim(), season, episode)
    }}
  >
    <h2>{t('identify.choose')}</h2>
    <div class="finder">
      <Search size={18} /><input
        aria-label={t('identify.name')}
        placeholder={t('identify.name')}
        bind:value={query}
        oninput={(event) => {
          const typed = key(event.currentTarget.value)
          title = typed ? (library.titles.exact(typed)?.title ?? '') : ''
        }}
      />
    </div>
    <div class="options" role="radiogroup" aria-label={t('fields.series')}>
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
            <b>{t('identify.create', { title: query.trim() })}</b>
          </span>
          {#if title === query.trim()}<CheckCircle2 />{/if}
        </button>
      {/if}
    </div>
    <div class="pair">
      <label>
        {t('fields.season')}<input required type="number" min="0" max="999" bind:value={season} />
      </label>
      <label>
        {t('fields.episode')}<input required type="number" min="0" max="99999" bind:value={episode} />
      </label>
    </div>
    <p class="keys-note">
      <Info size={17} />{t('identify.unchanged')}{season === 0
        ? ' ' + t('identify.seasonZero', { name: seasonName(0) })
        : ''}
    </p>
    <div class="actions">
      <button type="button" class="btn plain" onclick={cancel}>{t('common.cancel')}</button>
      <button class="btn primary" type="submit" disabled={!title.trim()}>
        <Link />{t('identify.link')}
      </button>
    </div>
  </form>
</div>
