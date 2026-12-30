<script lang="ts">
  import { onDestroy } from 'svelte'
  import { ArrowLeft, File, Info, Link } from '@lucide/svelte'
  import { link } from '../commands/episodes'
  import { basename, clock, dirname, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { trackLabel } from '../lib/tracks'
  import type { Media, Series } from '../lib/types'
  import SeriesPicker from '../parts/SeriesPicker.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  let { m: file, as }: { m: Media; as?: Media } = $props()
  // Track metadata can arrive after the form opens.
  let m = $derived(library.find(file.id) ?? file)
  let all = $derived(library.series)
  const cancel = () => (router.identifying = undefined)
  // svelte-ignore state_referenced_locally
  const start = as ?? m
  // svelte-ignore state_referenced_locally
  const waiting = all.filter((s) =>
    s.items.some(
      (e) =>
        e.missing && e.season === start.season && e.episode === start.episode && e.kind === start.kind,
    ),
  )
  // svelte-ignore state_referenced_locally
  const known = as || !m.unsure ? start.title : waiting.length === 1 ? waiting[0].title : ''
  // A header search can unmount this form before the user finishes editing.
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
  function note(s: Series) {
    const seasons = new Set(s.items.map((e) => e.season).filter(Boolean)).size
    const total = t('counts.seasons', { n: seasons || 1 }) + '. '
    if (!s.items.some((e) => e.season === season)) {
      return total + (season ? t('identify.noSeason', { season }) : t('identify.noSpecials'))
    }
    const at = s.items.find(
      (e) =>
        e.season === season &&
        e.episode === episode &&
        (e.season > 0 || e.kind === start.kind) &&
        e.id !== m.id,
    )
    const state = !at || at.missing ? 'missing' : 'present'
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
    <SeriesPicker bind:query bind:title {note} />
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
