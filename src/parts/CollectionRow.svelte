<script lang="ts">
  import { ChevronRight, Star, ScanSearch, Ellipsis, Play, FolderX } from '@lucide/svelte'
  import { genre, shortFacts, identity } from '../lib/artwork'
  import { clock, place, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import { playOrLocate } from '../commands/playback.svelte'
  import type { Series } from '../lib/types'
  import { menu, dialogs } from '../state/dialogs.svelte'
  import { router } from '../state/router.svelte'
  import { library } from '../state/library.svelte'
  import { artwork } from '../state/artwork.svelte'
  import Artwork from './Artwork.svelte'
  import Still from './Still.svelte'
  import LoadingRows from './LoadingRows.svelte'
  let { s, solo = false }: { s: Series; solo?: boolean } = $props()
  let m = $derived(s.current)
  let meta = $derived(artwork.of(m))
  let pending = $derived(artwork.matching === identity(m))
</script>

<article class={['collection', { solo }]}>
  <button
    class="poster"
    data-series={s.title}
    oncontextmenu={(e) => menu.open(e, { series: s })}
    onclick={() => router.open(s)}
    aria-label={t('library.episodesOf', { title: s.title })}
  >
    <Artwork item={m} />
    {#if library.offline(m)}<span class="badge"><FolderX size={15} />{t('episode.offline')}</span>{/if}
    {#if m.position && !m.watched}<div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
  </button>
  <div class="overview">
    <div class="series-title">
      <button onclick={() => router.open(s)}><h2 title={s.title}>{s.title}</h2></button>
      <button
        class="icon"
        title={t('menus.series')}
        aria-label={t('menus.of', { title: s.title })}
        aria-haspopup="menu"
        onclick={(e) => menu.open(e, { series: s })}><Ellipsis /></button
      >
    </div>
    <div class="metadata meta-line">
      {#if meta}
        {#if meta.score}<b><Star size={16} fill="currentColor" />{(meta.score / 10).toFixed(1)}</b>{/if}
        {#each shortFacts(meta) as fact}<span>{fact}</span>{/each}
      {:else}{t('counts.episodes', { n: s.items.length })}{/if}
    </div>
    {#if meta?.genres.length}<p class="genres">
        {meta.genres.slice(0, 4).map(genre).join(', ')}
      </p>{/if}
    {#if meta?.synopsis}<p class="blurb reveal">{meta.synopsis}</p>
    {:else if pending && !meta}<LoadingRows rows={2} />
    {:else if !meta}
      <p class="metadata">
        {place(m)}
        {#if m.duration}<span>{clock(m.duration)}</span>{/if}
      </p>
    {/if}
    <div class="actions">
      {#if meta}
        <button class="go" onclick={() => dialogs.show('match', { m })}
          >{t('library.info')}<ChevronRight size={16} /></button
        >
      {:else if pending}<span role="status">{t('library.findingInfo')}</span>
      {:else}
        <button class="go" onclick={() => dialogs.show('match', { m })}
          ><ScanSearch size={17} />{t('library.findInfo')}</button
        >
      {/if}
    </div>
  </div>
  {#if solo && !router.hidden(m) && !library.unavailable(m)}
    <button
      class="preview"
      onclick={() => playOrLocate(m)}
      aria-label={t('library.action.play', { title: place(m) })}
    >
      <Still {m} />
      <span class="frame-caption">
        <Play size={16} fill="currentColor" />{place(m)}
        {#if m.position && !m.watched}<span>{clock(m.position)}</span>{/if}
      </span>
    </button>
  {/if}
</article>

<style>
  .collection {
    display: flex;
    align-items: center;
    gap: 1.6rem;
    min-width: 0;
    container-type: inline-size;
  }
  .collection.solo {
    gap: 2.3rem;
  }
  .poster {
    width: min(32%, 13.4rem);
    flex: none;
    border-radius: 0.68rem;
  }
  .poster:hover,
  .preview:hover {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }
  .overview {
    flex: 1;
    min-width: 0;
    align-self: center;
    display: flex;
    flex-direction: column;
    gap: 0.82rem;
  }
  .series-title {
    display: flex;
    align-items: center;
    gap: 0.6rem;
  }
  .series-title button:first-child {
    min-width: 0;
    text-align: left;
  }
  h2,
  .genres,
  .blurb {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 1.55rem;
    line-height: 1.2;
  }
  .solo h2 {
    font-size: 1.95rem;
  }
  .meta-line {
    align-items: center;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .meta-line b {
    display: flex;
    align-items: center;
    gap: 0.38rem;
    color: var(--accent);
    font-weight: 600;
  }
  .genres {
    font-weight: 600;
    color: var(--fg);
    -webkit-line-clamp: 1;
    line-clamp: 1;
  }
  .blurb {
    line-height: 1.62;
    color: var(--secondary);
    -webkit-line-clamp: 3;
    line-clamp: 3;
    max-width: 45rem;
  }
  .solo .blurb {
    -webkit-line-clamp: 4;
    line-clamp: 4;
  }
  .go {
    color: var(--accent);
    font-weight: 600;
    padding: 0.3rem 0;
    gap: 0.35rem;
  }
  .go:hover {
    text-decoration: underline;
  }
  .preview {
    position: relative;
    width: 31%;
    flex: none;
    overflow: hidden;
    border-radius: 0.8rem;
    isolation: isolate;
  }
  .preview :global(.thumb) {
    width: 100%;
    overflow: hidden;
  }
  .preview :global(img) {
    transition: transform 0.3s;
  }
  .preview:hover :global(img) {
    transform: scale(1.04);
  }
  .frame-caption {
    position: absolute;
    inset: auto 0 0;
    padding: 2rem 1.15rem 1rem;
    display: flex;
    align-items: center;
    gap: 0.6rem;
    background: linear-gradient(transparent, #07060bd9);
    font-size: 0.96rem;
    color: #fff;
  }
  .frame-caption span {
    margin-inline-start: auto;
    font-variant-numeric: tabular-nums;
  }
  @container (max-width:66rem) {
    .preview {
      display: none;
    }
  }
  @container (max-width:37rem) {
    .blurb {
      display: none;
    }
    .overview {
      gap: 0.45rem;
    }
    .genres {
      font-size: 0.94rem;
    }
  }
</style>
