<script lang="ts">
  import { SearchX, FunnelX, GalleryVerticalEnd, File, FolderOpen } from '@lucide/svelte'
  import { reveal } from '../commands/episodes'
  import { playOrLocate } from '../commands/playback.svelte'
  import { basename, clock, dirname, place, plural, progress } from '../lib/format'
  import { find, nextEpisode, started } from '../lib/series'
  import { key } from '../lib/titles'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import PlayButton from '../parts/PlayButton.svelte'
  import SeriesCard from '../parts/SeriesCard.svelte'
  import Still from '../parts/Still.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  let query = $derived(router.query)
  let tab = $derived(router.searchTab)
  let raw = $derived(find(library.series, library.episodes, query))
  let series = $derived(raw.series.filter((s) => tab === 'Todas' || s.status === tab))
  let files = $derived(raw.files.filter((m) => tab === 'Todas' || library.ownerOf(m)?.status === tab))
  let episodes = $derived(
    series.slice(0, 3).flatMap((s) => {
      const next = nextEpisode(s.items, s.current)?.media
      return next && s.status === 'En curso' ? [s.current, next] : [s.current]
    }),
  )
  let count = $derived(series.length + episodes.length + files.length)
  const hidden = (m: Media) => preferences.saved.spoilers && !started(m) && !m.unsure
  // Si lo escrito coincide con el nombre del archivo, mostrarlo no revela nada nuevo.
  const fileName = (m: Media) =>
    hidden(m) && !key(basename(m.path)).includes(key(query))
      ? m.title + ' · ' + place(m)
      : basename(m.path)
</script>

<div class="heading results-title"><h1>Resultados para «{query.trim()}»</h1></div>
<div class="tabs results-tabs">
  {#each library.filters as t}<button
      class={[{ active: tab === t }]}
      aria-current={tab === t ? 'true' : undefined}
      onclick={() => (router.searchTab = t)}
    >
      {t}
    </button>{/each}
  <span role="status">{count ? plural(count, 'resultado') : 'Sin coincidencias'}</span>
</div>
{#if count}
  <div class={['results', { single: !series.length }]}>
    {#if series.length}
      <section>
        <h2>{series.length === 1 ? 'Serie' : 'Series'}</h2>
        {#if series.length === 1}
          {const s = $derived(series[0])}
          <button class="big" data-series={s.title} onclick={() => router.open(s)}>
            <div class="poster"><Artwork item={s.current} /></div>
            <h3>{s.title}</h3>
          </button>
          <p>
            {plural(new Set(s.items.map((m) => m.season).filter(Boolean)).size || 1, 'temporada')} · {s.status ===
            'En curso'
              ? 'En curso'
              : s.status === 'Pausadas'
                ? 'En pausa'
                : s.status.slice(0, -1)}
          </p>
          <div class="bar">
            <i style:width={(100 * s.items.filter((m) => m.watched).length) / s.items.length + '%'}></i>
          </div>
          <button class="btn" onclick={() => router.open(s)}>
            <GalleryVerticalEnd />Ver episodios
          </button>
        {:else}
          <div class="shelf">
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
        {#each files.slice(0, 30) as m (m.id)}
          <div class="row file">
            <File />
            <button class="grow" title="Reproducir" onclick={() => playOrLocate(m)}>
              <h3>{fileName(m)}</h3>
              <p>{dirname(m.path).split(/[/\\]/).filter(Boolean).slice(-3).join(' / ')}</p>
            </button>
            <button class="btn outline" onclick={() => reveal(m.id)}>
              <FolderOpen />Ver carpeta
            </button>
          </div>
        {/each}
        {#if files.length > 30}<p class="more">
            Hay {files.length - 30} archivos más. Escribe algo más para acotar la búsqueda.
          </p>{/if}
      {/if}
    </section>
  </div>
{:else if tab !== 'Todas' && raw.series.length + raw.files.length}
  <div class="empty">
    {#if raw.series.length}<div class="thumb">
        <Artwork item={raw.series[0].current} />
      </div>{:else}<SearchX />{/if}
    <h2>
      Ninguna serie {{
        'En curso': 'en curso',
        Pendientes: 'pendiente',
        Pausadas: 'en pausa',
        Terminadas: 'terminada',
      }[tab]} coincide con «{query.trim()}»
    </h2>
    <p>Puedes buscar en toda la biblioteca sin cambiar lo que escribiste.</p>
    <button class="btn primary" onclick={() => (router.searchTab = 'Todas')}>
      <FunnelX />Quitar filtros
    </button>
  </div>
{:else}
  <div class="empty">
    <SearchX />
    <h2>Sin resultados para «{query.trim()}»</h2>
    <p>Prueba con otro título, con el nombre del archivo o con su carpeta.</p>
    <button
      class="btn"
      onclick={() => {
        router.query = ''
        router.searchbox.focus()
      }}
    >
      Borrar búsqueda
    </button>
  </div>
{/if}
