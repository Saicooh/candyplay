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
  import { artKey } from '../lib/titles'
  import { pick, trackLabel } from '../lib/tracks'
  import type { Series } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  /** Portada del episodio en curso. En la ficha es más baja y muestra las pistas. */
  let { s, compact = false }: { s: Series; compact?: boolean } = $props()
  let m = $derived(s.current)
  let choice = $derived(library.choiceOf(m))
  let tracks = $derived(files.of(m)?.tracks ?? [])
  let audio = $derived(pick(tracks, 'audio', choice.audio, preferences.saved.audio))
  let sub = $derived(pick(tracks, 'sub', choice.sub, preferences.saved.subs))
  let last = $derived(
    library.totalOf(s.title, m.season) ||
      Math.max(...s.items.filter((e) => e.season === m.season).map((e) => e.episode)),
  )
</script>

<section class={['hero banner', { compact }]}>
  <Artwork item={m} hero light={preferences.light} />
  <div class="copy">
    <div class="head">
      {#if artKey(m.title) === 'art3'}<img
          class="show-logo"
          alt="Frieren"
          src="/art/frieren.png"
        />{:else}<h1 title={m.title}>{m.title}</h1>{/if}
      {#if compact && tracks.length}
        <div class="using">
          {#if audio}<span><Volume2 size={17} />{trackLabel(audio)}</span>{/if}
          <span><Captions size={17} />{sub ? trackLabel(sub) : 'Sin subtítulos'}</span>
        </div>
      {/if}
    </div>
    <h3>
      {#if m.season}Temporada {m.season} <b>·</b>{/if}
      {episodeName(m)}{compact ? ' de ' + last : ''}
    </h3>
    {#if !compact}
      <div class="timeline">
        {#if m.duration && !m.watched && m.position}
          <div class="bar"><i style:width={progress(m) + '%'}></i></div>
          {clock(m.position)}<span> /　{clock(m.duration)}</span>
        {:else}{plural(s.items.length, 'episodio')}　·　{m.watched ? 'Serie terminada' : 'Por ver'}{/if}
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
          title="Opciones de la serie"
          onclick={(e) => menu.open(e, { series: s })}
        >
          <Ellipsis />
        </button>{/if}
    </div>
  </div>
</section>
