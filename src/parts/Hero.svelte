<script lang="ts">
  import {
    Captions,
    Ellipsis,
    FolderSearch,
    GalleryVerticalEnd,
    Play,
    RefreshCw,
    Volume2,
  } from '@lucide/svelte'
  import { changeTracks } from '../commands/episodes'
  import { playOrLocate } from '../commands/playback.svelte'
  import { clock, episodeName, plural, progress } from '../lib/format'
  import { artwork } from '../state/artwork.svelte'
  import { hueOf, safeTotal } from '../lib/artwork'
  import { pick, trackLabel } from '../lib/tracks'
  import type { Series, Media } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  /** Portada del episodio en curso. En la ficha es más baja y muestra las pistas. */
  let { s, compact = false, featured }: { s: Series; compact?: boolean; featured?: Media } = $props()
  let m = $derived(featured ?? s.current)
  let choice = $derived(library.choiceOf(m))
  let tracks = $derived(files.of(m)?.tracks ?? [])
  let audio = $derived(pick(tracks, 'audio', choice.audio, preferences.saved.audio))
  let sub = $derived(pick(tracks, 'sub', choice.sub, preferences.saved.subs))
  let meta = $derived(artwork.of(m))
  let tint = $derived(
    meta?.color?.match(/^#[a-f0-9]{6}$/i) ? meta.color : 'hsl(' + hueOf(m.title) + ' 52% 56%)',
  )
  let last = $derived(
    safeTotal(
      library.totalOf(s.title, m.season),
      meta?.episodes,
      s.items.filter((e) => e.season === m.season),
    ),
  )
  let nativeTitle = $derived(
    meta?.native && meta.native.toLocaleLowerCase() !== m.title.toLocaleLowerCase() ? meta.native : '',
  )
</script>

<section class={['hero banner', { compact }]} style:--art-color={tint}>
  <Artwork item={m} hero light={preferences.light} />
  <div class="copy">
    <div class="head">
      <Artwork item={m} role="logo" />
      <div class="wordmark">
        <h1 class={{ long: m.title.length > 28 }} title={m.title}>{m.title}</h1>
        {#if nativeTitle && !compact}<span>{nativeTitle}</span>{/if}
      </div>
      {#if compact && tracks.length}
        <div class="using">
          {#if audio}<span title={trackLabel(audio)}
              ><Volume2 size={17} />{trackLabel(audio).split(' · ')[0]}</span
            >{/if}
          <span title={sub ? trackLabel(sub) : ''}
            ><Captions size={17} />{sub ? trackLabel(sub).split(' · ')[0] : 'Sin subtítulos'}</span
          >
        </div>
      {/if}
    </div>
    <h3>
      {#if m.season}Temporada {m.season} <b>·</b>{/if}
      {episodeName(m)}{compact && last && last >= m.episode ? ' de ' + last : ''}
    </h3>
    {#if !compact}
      <div class="timeline">
        {#if m.duration && !m.watched && m.position}
          <div class="bar"><i style:width={progress(m) + '%'}></i></div>
          {clock(m.position)}<span> /　{clock(m.duration)}</span>
        {:else}{plural(s.items.length, 'episodio')}　·　{m.watched
            ? s.items.length === 1
              ? 'Visto'
              : 'Vistos'
            : 'Por ver'}{/if}
      </div>
    {/if}
    <div class="actions">
      <button class="btn primary" onclick={() => playOrLocate(m)}>
        {#if library.offline(m)}<RefreshCw />Reintentar{:else if m.missing}<FolderSearch
          />Localizar{:else}<Play size={19} fill="currentColor" />{m.watched
            ? 'Volver a ver'
            : m.position
              ? 'Continuar' + (compact ? ' desde ' + clock(m.position) : '')
              : 'Reproducir'}{/if}
      </button>
      {#if !compact}<button class="btn" onclick={() => router.open(s)}>
          <GalleryVerticalEnd />Episodios
        </button>
      {:else if !library.unavailable(m)}<button class="btn" onclick={() => changeTracks(m)}>
          <Captions />Cambiar pistas
        </button>{/if}
      {#if compact}<button
          class="btn square"
          aria-label={'Opciones de ' + s.title}
          aria-haspopup="menu"
          title="Opciones de la serie"
          onclick={(e) => menu.open(e, { series: { ...s, current: m } })}
        >
          <Ellipsis />
        </button>{/if}
    </div>
  </div>
</section>
