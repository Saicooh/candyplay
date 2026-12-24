<script lang="ts">
  import { SearchX, FunnelX, GalleryVerticalEnd, File, FolderOpen } from '@lucide/svelte'
  import { reveal } from '../commands/episodes'
  import { addFolder } from '../commands/folders.svelte'
  import { arrows } from '../commands/keys'
  import { playOrLocate } from '../commands/playback.svelte'
  import { basename, clock, dirname, place, plural, progress } from '../lib/format'
  import { find, nextEpisode, started } from '../lib/series'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import More from '../parts/More.svelte'
  import PlayButton from '../parts/PlayButton.svelte'
  import SeriesCard from '../parts/SeriesCard.svelte'
  import Still from '../parts/Still.svelte'
  import { library } from '../state/library.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { PAGE, router } from '../state/router.svelte'
  let query = $derived(router.query)
  let tab = $derived(router.searchTab)
  let raw = $derived(find(library.series, library.episodes, query, (m) => artwork.of(m)?.aliases ?? []))
  let series = $derived(raw.series.filter((s) => tab === 'Todas' || s.status === tab))
  let primary = $derived(series[0])
  let files = $derived(raw.files.filter((m) => tab === 'Todas' || library.ownerOf(m)?.status === tab))
  let episodes = $derived(
    series.slice(0, 3).flatMap((s) => {
      const next = nextEpisode(s.items, s.current)?.media
      return next && s.status === 'En curso' ? [s.current, next] : [s.current]
    }),
  )
  let count = $derived(series.length + episodes.length + files.length)
  const hidden = (m: Media) => preferences.saved.spoilers && !started(m) && !m.unsure
  // Una coincidencia como «mkv» tampoco debe revelar el título de un episodio.
  const fileName = (m: Media) => (hidden(m) ? m.title + ' · ' + place(m) : basename(m.path))
</script>

{#if raw.series.length || raw.files.length}
  <div class="heading results-title"><h1>Resultados</h1></div>
  <div class="tabs results-tabs">
    {#each library.filters as t}<button
        class={[{ active: tab === t }]}
        aria-current={tab === t ? 'true' : undefined}
        onclick={() => {
          router.searchTab = t
          router.rows = PAGE
        }}
      >
        {t}
      </button>{/each}
    {#if count}<span role="status">{plural(count, 'resultado')}</span>{/if}
  </div>
{/if}
{#if count}
  <div class={['results', { single: !series.length }]}>
    {#if series.length}
      <section>
        <h2>{series.length === 1 ? 'Serie' : 'Series'}</h2>
        {#if series.length === 1}
          <button class="big" data-series={primary.title} onclick={() => router.open(primary)}>
            <div class="poster"><Artwork item={primary.current} /></div>
            <h3>{primary.title}</h3>
          </button>
          <p>
            {plural(new Set(primary.items.map((m) => m.season).filter(Boolean)).size || 1, 'temporada')} ·
            {primary.status === 'En curso'
              ? 'En curso'
              : primary.status === 'Pausadas'
                ? 'En pausa'
                : primary.status.slice(0, -1)}
          </p>
          <div class="bar">
            <i
              style:width={(100 * primary.items.filter((m) => m.watched).length) / primary.items.length +
                '%'}
            ></i>
          </div>
          <button class="btn" onclick={() => router.open(primary)}>
            <GalleryVerticalEnd />Ver episodios
          </button>
        {:else}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="shelf" onkeydown={arrows}>
            {#each series as s (s.title)}
              <SeriesCard {s} plain />
            {/each}
          </div>
        {/if}
      </section>
    {/if}
    <section>
      {#if episodes.length}
        <h2>Episodios</h2>
        {#each episodes as m (m.id)}
          <div class="row">
            <Still {m} hidden={hidden(m)} />
            <div class="grow">
              <h3>{series.length > 1 ? m.title + ' · ' : ''}{place(m)}</h3>
              <p>
                {#if m.watched}Visto{:else if m.position}En curso · {clock(m.position)} de {clock(
                    m.duration,
                  )}{:else}Pendiente{hidden(m) ? ' · Detalles ocultos' : ''}{/if}
              </p>
              {#if m.position && !m.watched}<div class="bar">
                  <i style:width={progress(m) + '%'}></i>
                </div>{/if}
            </div>
            <PlayButton {m} />
          </div>
        {/each}
      {/if}
      {#if files.length}
        <h2>{files.length === 1 ? 'Archivo' : 'Archivos'}</h2>
        {#each files.slice(0, router.rows) as m (m.id)}
          <div class="row file">
            <File />
            <button class="grow" title="Reproducir" onclick={() => playOrLocate(m)}>
              <h3>{fileName(m)}</h3>
              <p>{dirname(m.path).split(/[/\\]/).filter(Boolean).slice(-3).join(' / ')}</p>
            </button>
            <button
              class="btn outline"
              aria-label="Ver carpeta"
              title="Ver carpeta"
              onclick={() => reveal(m.id)}
            >
              <FolderOpen /><span>Ver carpeta</span>
            </button>
          </div>
        {/each}
        {#if files.length > router.rows}
          {#key router.rows}<More onmore={() => (router.rows += PAGE)} />{/key}
        {/if}
      {/if}
    </section>
  </div>
{:else if tab !== 'Todas' && raw.series.length + raw.files.length}
  <div class="empty">
    {#if raw.series.length}<div class="thumb">
        <Artwork item={raw.series[0].current} />
      </div>{:else}<SearchX />{/if}
    <h2 role="status">Sin resultados en «{tab}»</h2>
    <button class="btn primary" onclick={() => (router.searchTab = 'Todas')}>
      <FunnelX />Quitar filtros
    </button>
  </div>
{:else if !library.db.items.length}
  <div class="empty">
    <FolderOpen />
    <h2 role="status">Tu biblioteca está vacía</h2>
    <button class="btn primary" onclick={addFolder}>Añadir carpeta</button>
  </div>
{:else}
  <div class="empty">
    <SearchX />
    <h2 role="status">Sin resultados para «{query.trim()}»</h2>
    <p>Prueba otro título, archivo o carpeta.</p>
    <button
      class="btn"
      onclick={() => {
        router.clearSearch()
        router.searchbox.focus()
      }}
    >
      Borrar búsqueda
    </button>
  </div>
{/if}
