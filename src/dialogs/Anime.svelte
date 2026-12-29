<script lang="ts">
  import { Bookmark, Check, ExternalLink, GalleryVerticalEnd, Play, Star, X } from '@lucide/svelte'
  import { t, decimal } from '../lib/i18n'
  import { genre } from '../lib/artwork'
  import { tag } from '../lib/format'
  import { playOrLocate } from '../commands/playback.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { load, openTrailer } from '../discovery/api'
  import { nameOf, countdown, premiere } from '../discovery/anime'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { fadeImage } from '../parts/fadeImage'
  const original = dialogs.anime!
  const feed = new Resource(() => load('detail', { id: original.id }))
  let detail = $derived(feed.data?.Media)
  let a = $derived(detail ?? original)
  let next = $derived(a.nextAiringEpisode)
  let local = $derived(discovery.local.get(a.id))
  function episodes() {
    if (!local) return
    dialogs.close()
    router.open(local.series, local.episode)
  }
  let saved = $derived(discovery.planned.has(a.id))
  let error = $state('')
  let bannerReady = $state(false)
  let bannerFailed = $state(false)
  let trailer = $derived(
    detail?.trailer?.site === 'youtube' && /^[\w-]{11}$/.test(detail.trailer.id)
      ? detail.trailer.id
      : '',
  )
  let summary = $derived(
    detail?.description
      ?.replace(/<br\s*\/?>/gi, '\n')
      .replace(/<[^>]+>/g, '')
      .replace(/\n{3,}/g, '\n\n')
      .replaceAll('&amp;', '&')
      .replaceAll('&#039;', "'")
      .replaceAll('&quot;', '"')
      .trim(),
  )
  async function watch() {
    try {
      await openTrailer(trailer)
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="cover">
  {#if original.coverImage.extraLarge}
    <img
      class={{ preview: !feed.error && !bannerFailed && (!detail || !!detail.bannerImage) }}
      src={original.coverImage.extraLarge}
      {@attach fadeImage(original.coverImage.extraLarge)}
      alt=""
      referrerpolicy="no-referrer"
    />
  {/if}
  {#if detail?.bannerImage}
    <img
      class={['backdrop', { ready: bannerReady }]}
      src={detail.bannerImage}
      alt=""
      referrerpolicy="no-referrer"
      onload={() => (bannerReady = true)}
      onerror={() => (bannerFailed = true)}
    />
  {/if}
  <button class="icon" aria-label={t('dialogs.close')} onclick={dialogs.close}><X /></button>
</div>
<div class="text">
  <div class="facts">
    {#if a.averageScore}<b><Star size={16} fill="currentColor" /> {decimal(a.averageScore / 10, 1)}</b
      >{/if}
    <span>AniList</span>
    {#if a.format}<span
        >{a.format === 'MOVIE'
          ? t('artwork.movie')
          : a.format === 'TV_SHORT'
            ? t('artwork.short')
            : a.format}</span
      >{/if}
    {#if a.episodes}<span>{t('artwork.episodes', { n: a.episodes })}</span>{/if}
    {#if a.status === 'NOT_YET_RELEASED'}<span>{premiere(a, discovery.now)}</span>
    {:else if a.startDate.year}<span>{a.startDate.year}</span>{/if}
    {#if next && next.airingAt * 1000 > discovery.now}
      <b>{t('format.episode', { n: next.episode })} · {countdown(next.airingAt, discovery.now)}</b>
    {:else if a.status === 'RELEASING'}<b>{t('discovery.airing')}</b>{/if}
  </div>
  <h2>{nameOf(original)}</h2>
  <div class="actions">
    {#if local}
      {#if !library.unavailable(local.episode)}
        <button class="btn primary" onclick={() => local && playOrLocate(local.episode)}
          ><Play fill="currentColor" size={18} />{t(
            local.finished
              ? 'actions.again'
              : local.episode.position
                ? 'actions.resume'
                : 'actions.play',
          )} · {tag(local.episode)}</button
        >
      {/if}
      <button class="btn" onclick={episodes}><GalleryVerticalEnd />{t('hero.episodes')}</button>
      {#if local.finished}<span><Check size={17} />{t('status.finished')}</span>{/if}
    {/if}
    {#if !local || saved}
      <button
        class={['btn', { primary: !saved }]}
        aria-pressed={saved}
        onclick={() => discovery.toggle(original)}
      >
        {#if saved}<Check />{t('discovery.remove')}{:else}<Bookmark />{t('discovery.add')}{/if}
      </button>
    {/if}
    {#if trailer}<button class="btn reveal" onclick={watch}
        ><ExternalLink size={18} />{t('discovery.trailer')}</button
      >{/if}
  </div>
  {#if error}<p role="status">{error}</p>{/if}
  {#if feed.error}
    <FeedStatus resource={feed} />
  {:else if detail}
    <div class="reveal">
      <p class="genres">{detail.genres.map(genre).join(' · ')}</p>
      {#if summary}<p class="summary">{summary}</p>{/if}
      {#if detail.characters?.nodes.length}
        <h3>{t('discovery.characters')}</h3>
        <div class="cast">
          {#each detail.characters.nodes as person}
            <div title={person.name.full}>
              <span class="avatar">
                {#if person.image.medium}
                  <img
                    src={person.image.medium}
                    {@attach fadeImage(person.image.medium)}
                    alt=""
                    referrerpolicy="no-referrer"
                  />
                {/if}
              </span>
              {person.name.full}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {:else}
    <div role="status" aria-label={t('discovery.loading')} class="skeleton">
      <div aria-hidden="true">
        <i class="genre-line"></i>
        <i></i><i></i><i></i><i class="short"></i>
        <i class="section-line"></i>
        <div class="cast">
          {#each Array(6) as _}<span class="avatar portrait-placeholder"></span>{/each}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .cover {
    height: clamp(9rem, 25vh, 15rem);
  }
  .cover img {
    object-position: center 32%;
  }
  .preview {
    filter: blur(10px) brightness(0.76);
    transform: scale(1.08);
  }
  .backdrop {
    position: absolute;
    inset: 0;
    opacity: 0;
  }
  .backdrop.ready {
    opacity: 1;
  }
  .skeleton i {
    margin-bottom: 0.73rem;
  }
  .skeleton .genre-line {
    width: 43%;
    margin-bottom: 1.35rem;
  }
  .skeleton .short {
    width: 69%;
  }
  .skeleton .section-line {
    width: 21%;
    height: 1rem;
    margin: 2rem 0 1rem;
  }
  @media (prefers-reduced-motion: no-preference) {
    .cover img {
      transition:
        opacity 0.42s ease,
        filter 0.42s ease,
        transform 0.42s ease;
    }
  }
  .facts,
  .facts b,
  .actions span {
    display: flex;
    align-items: center;
    gap: 0.38rem;
  }
  .facts {
    gap: 0.6rem 1rem;
    color: var(--secondary);
    font-size: 0.93rem;
    margin-bottom: 0.55rem;
    flex-wrap: wrap;
  }
  .facts b {
    color: var(--accent);
    font-weight: 600;
  }
  .actions {
    flex-wrap: wrap;
    margin-bottom: 1.5rem;
  }
  .actions span {
    color: var(--info);
  }
  :global(.picture) .text p.summary {
    white-space: pre-line;
    line-height: 1.55;
    max-width: none;
  }
  .genres {
    margin-bottom: 0.7rem;
    font-weight: 600;
    color: var(--fg);
  }
  h3 {
    margin: 1.55rem 0 0.8rem;
  }
  .cast {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 1rem;
    text-align: center;
    font-size: 0.9rem;
  }
  .cast div {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .avatar {
    display: block;
    overflow:hidden;
    background:var(--control);
    aspect-ratio: 1;
    border-radius: 50%;
    margin-bottom: 0.55rem;
  }
  .avatar img {
    display:block;
    width:100%;
    height:100%;
    object-fit:cover;
    object-position:center 22%;
  }
</style>
