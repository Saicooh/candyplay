<script lang="ts">
  import { Compass, SearchX, FunnelX, GalleryVerticalEnd, File, FolderOpen } from '@lucide/svelte'
  import { reveal } from '../commands/episodes'
  import { addFolder } from '../commands/folders.svelte'
  import { arrows } from '../commands/keys'
  import { playOrLocate } from '../commands/playback.svelte'
  import { basename, dirname, episodeTitle, place, progress, reached } from '../lib/format'
  import { t } from '../lib/i18n'
  import { nextEpisode, search } from '../lib/series'
  import { indexTitles } from '../lib/titles'
  import { discovery } from '../discovery/state.svelte'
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
  let titles = $derived(indexTitles(library.visible, (m) => artwork.of(m)?.aliases ?? []))
  let raw = $derived(search(titles, library.paths, query))
  let series = $derived(tab === 'all' ? raw.series : raw.series.filter((s) => s.status === tab))
  let primary = $derived(series[0])
  let files = $derived(
    tab === 'all' ? raw.files : raw.files.filter((m) => library.ownerOf(m)?.status === tab),
  )
  let episodes = $derived(
    series.slice(0, 3).flatMap((s) => {
      const next =
        s.status === 'watching' && nextEpisode(s.items, s.current, undefined, library.seasonEnd)
      return next && !next.gap && !next.media.omitted ? [s.current, next.media] : [s.current]
    }),
  )
  let count = $derived(series.length + episodes.length + files.length)
  function explore() {
    const term = query.trim()
    discovery.choose('search', term)
    router.go('explore')
  }
  const hidden = (m: Media) => preferences.saved.spoilers && !library.reached(m) && !m.unsure
  // Even an extension search can match filenames containing spoilers.
  const fileName = (m: Media) => (hidden(m) ? episodeTitle(m) : basename(m.path))
</script>

{#snippet online()}
  <button class="btn primary" onclick={explore}>
    <Compass />{t('results.explore', { query: query.trim() })}
  </button>
{/snippet}
{#if raw.series.length || raw.files.length}
  <div class="heading results-title"><h1>{t('places.results')}</h1></div>
  <div class="tabs results-tabs">
    {#each library.filters as f}<button
        class={[{ active: tab === f }]}
        aria-current={tab === f ? 'true' : undefined}
        onclick={() => {
          router.searchTab = f
          router.rows = PAGE
        }}
      >
        {t(`filters.${f}`)}
      </button>{/each}
    {#if count}<span role="status">{t('results.count', { n: count })}</span>{/if}
  </div>
{/if}
{#if count}
  <div class={['results', { single: !series.length }]}>
    {#if series.length}
      <section>
        <h2>{t('results.series', { n: series.length })}</h2>
        {#if series.length === 1}
          <button class="big" data-series={primary.title} onclick={() => router.open(primary)}>
            <div class="poster"><Artwork item={primary.current} /></div>
            <h3>{primary.title}</h3>
          </button>
          <p class="metadata">
            <span
              >{t('counts.seasons', {
                n: new Set(primary.items.map((m) => m.season).filter(Boolean)).size || 1,
              })}</span
            >
            <span>{t(`status.${primary.status}`)}</span>
          </p>
          <div class="bar">
            <i
              style:width={(100 * primary.items.filter((m) => m.watched).length) / primary.items.length +
                '%'}
            ></i>
          </div>
          <button class="btn" onclick={() => router.open(primary)}>
            <GalleryVerticalEnd />{t('results.viewEpisodes')}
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
        <h2>{t('results.episodes')}</h2>
        {#each episodes as m (m.id)}
          <div class="row">
            <Still {m} hidden={hidden(m)} />
            <div class="grow">
              <h3>{series.length > 1 ? episodeTitle(m) : place(m)}</h3>
              <p class="inline-facts">
                {#if m.watched}
                  {t('episode.watched')}
                {:else if m.position}
                  <span>{t('episode.watching')}</span><span>{reached(m)}</span>
                {:else}
                  <span>{t('episode.pending')}</span>
                  {#if hidden(m)}<span>{t('results.hidden')}</span>{/if}
                {/if}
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
        <h2>{t('results.files', { n: files.length })}</h2>
        {#each files.slice(0, router.rows) as m (m.id)}
          <div class="row file">
            <File />
            <button class="grow" title={t('actions.play')} onclick={() => playOrLocate(m)}>
              <h3>{fileName(m)}</h3>
              <p>{dirname(m.path).split(/[/\\]/).filter(Boolean).slice(-3).join(' / ')}</p>
            </button>
            {#if !library.unavailable(m)}
              <button
                class="btn outline"
                aria-label={t('results.viewFolder')}
                title={t('results.viewFolder')}
                onclick={() => reveal(m.id)}
              >
                <FolderOpen /><span>{t('results.viewFolder')}</span>
              </button>
            {/if}
          </div>
        {/each}
        {#if files.length > router.rows}
          {#key router.rows}<More onmore={() => (router.rows += PAGE)} />{/key}
        {/if}
      {/if}
    </section>
  </div>
{:else if tab !== 'all' && raw.series.length + raw.files.length}
  <div class="empty">
    {#if raw.series.length}<div class="thumb">
        <Artwork item={raw.series[0].current} />
      </div>{:else}<SearchX />{/if}
    <h2 role="status">{t('results.noneIn', { filter: t(`filters.${tab}`) })}</h2>
    <button class="btn primary" onclick={() => (router.searchTab = 'all')}>
      <FunnelX />{t('results.clearFilters')}
    </button>
  </div>
{:else if !library.db.items.length}
  <div class="empty">
    <FolderOpen />
    <h2 role="status">{t('results.emptyLibrary')}</h2>
    <div class="actions">
      {@render online()}
      <button class="btn" onclick={addFolder}>{t('common.addFolder')}</button>
    </div>
  </div>
{:else}
  <div class="empty">
    <SearchX />
    <h2 role="status">{t('results.noneFor', { query: query.trim() })}</h2>
    <p>{t('results.tryAnother')}</p>
    <div class="actions">
      {@render online()}
      <button
        class="btn"
        onclick={() => {
          router.clearSearch()
          router.searchbox.focus()
        }}
      >
        {t('header.clearSearch')}
      </button>
    </div>
  </div>
{/if}
