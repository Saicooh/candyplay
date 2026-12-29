<script lang="ts">
  import {
    Bookmark,
    Check,
    ExternalLink,
    FolderPlus,
    GalleryVerticalEnd,
    ListChecks,
    Play,
    Star,
    X,
  } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { cardIds } from '../lib/activity'
  import Related from '../discovery/Related.svelte'
  import { episodeAt } from '../lib/lists'
  import { native } from '../state/native'
  import ListActivity from '../parts/ListActivity.svelte'
  import { formatLabel, genre } from '../lib/artwork'
  import { tag } from '../lib/format'
  import { playOrLocate } from '../commands/playback.svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { load, openTrailer } from '../discovery/api'
  import { nameOf, countdown, premiere, savedKey, scoreOf } from '../discovery/anime'
  import FeedStatus from '../discovery/FeedStatus.svelte'
  import { fadeImage } from '../parts/fadeImage'
  const original = dialogs.anime!
  const byMal = typeof original.id === 'string'
  const lookup = byMal ? { idMal: original.idMal } : { id: original.id }
  const feed = new Resource((signal) => load('detail', lookup, signal))
  // MAL supplies the score and synopsis. AniList adds the banner, cast and trailer when available.
  let detail = $derived(
    !byMal || feed.data?.Media?.idMal === original.idMal ? feed.data?.Media : undefined,
  )
  let a = $derived(original.mal ? original : (detail ?? original))
  let genres = $derived(original.mal?.genres ?? detail?.genres ?? [])
  let next = $derived(detail?.nextAiringEpisode ?? a.nextAiringEpisode)
  let local = $derived(discovery.local.get(original.id) ?? (detail && discovery.local.get(detail.id)))
  let exact = $derived(dialogs.airing ? episodeAt(local, dialogs.airing) : undefined)
  function episodes() {
    if (!local) return
    dialogs.close()
    router.open(local.series, local.episode)
  }
  let saved = $derived(discovery.planned.has(savedKey(original)))
  let showLists = $state(false)
  let error = $state('')
  let bannerReady = $state(false)
  let bannerFailed = $state(false)
  let trailer = $derived(
    detail?.trailer?.site === 'youtube' && /^[\w-]{11}$/.test(detail.trailer.id)
      ? detail.trailer.id
      : '',
  )
  let summary = $derived(
    (original.mal?.description ?? detail?.description)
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
      class={{ preview: !feed.error && !bannerFailed && (feed.busy || !!detail?.bannerImage) }}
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
    {#if a.averageScore}<b><Star size={16} fill="currentColor" /> {scoreOf(a)}</b>{/if}
    <span>{typeof a.id === 'string' ? 'MyAnimeList' : 'AniList'}</span>
    {#if a.format}<span>{formatLabel(a.format)}</span>{/if}
    {#if a.episodes}<span>{t('artwork.episodes', { n: a.episodes })}</span>{/if}
    {#if a.status === 'NOT_YET_RELEASED'}<span>{premiere(a, discovery.now)}</span>
    {:else if a.startDate.year}<span>{a.startDate.year}</span>{/if}
    {#if next && next.airingAt * 1000 > discovery.now}
      <b
        >{t('format.episode', { n: next.episode })}
        <span>{countdown(next.airingAt, discovery.now)}</span></b
      >
    {:else if a.status === 'RELEASING'}<b>{t('discovery.airing')}</b>{/if}
  </div>
  <h2>{nameOf(original)}</h2>
  {#if dialogs.airing && local && (!exact || library.unavailable(exact))}
    <p class="availability">
      {t('format.episode', { n: dialogs.airing })} / {t(
        exact && library.offline(exact) ? 'episode.offline' : 'lists.noFile',
      )}
    </p>
  {/if}
  <div class="actions">
    {#if local}
      {#if exact && !library.unavailable(exact) && exact.id !== local.episode.id}
        <button class="btn primary" onclick={() => exact && playOrLocate(exact)}
          ><Play size={18} fill="currentColor" />{t('actions.play')} {tag(exact)}</button
        >
      {/if}
      {#if !library.unavailable(local.episode)}
        <button class="btn primary" onclick={() => local && playOrLocate(local.episode)}
          ><Play fill="currentColor" size={18} />{t(
            local.finished
              ? 'actions.again'
              : local.episode.position
                ? 'actions.resume'
                : 'actions.play',
          )} <small>{tag(local.episode)}</small></button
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
    {#if native}
      <button class="btn" aria-expanded={showLists} onclick={() => (showLists = !showLists)}>
        <ListChecks />{t('dialogs.activity.title')}
      </button>
    {/if}
    {#if trailer}<button class="btn reveal" onclick={watch}
        ><ExternalLink size={18} />{t('discovery.trailer')}</button
      >{/if}
  </div>
  {#if showLists}
    <div class="lists">
      <ListActivity ids={cardIds(original, detail)} lookup={feed} />
    </div>
  {/if}
  {#if detail && local?.finished}<Related {detail} />{/if}
  {#if !local}
    <div class="missing">
      <p>{t('discovery.notLocal')}</p>
      <button class="btn outline" onclick={addFolder}
        ><FolderPlus size={18} />{t('common.addFolder')}</button
      >
    </div>
  {/if}
  {#if error}<p role="status">{error}</p>{/if}
  <FeedStatus resource={feed} />
  {#if detail || original.mal}
    <div class="reveal">
      {#if genres.length}<p class="genres">{genres.map(genre).join(', ')}</p>{/if}
      {#if summary}<p class="summary">{summary}</p>{/if}
      {#if detail && !local?.finished}<Related {detail} />{/if}
      {#if detail?.characters?.nodes.length}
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
  {:else if feed.busy}
    <div class="skeleton">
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
  .facts b span,
  .actions .primary small {
    color: inherit;
    font-weight: 400;
  }
  .actions {
    flex-wrap: wrap;
    margin-bottom: 1.5rem;
  }
  .actions span {
    color: var(--info);
  }
  .actions button[aria-expanded='true'] {
    color: var(--accent);
    background: var(--active);
  }
  .availability,
  .lists {
    margin-bottom: 1.4rem;
  }
  .missing {
    display: flex;
    gap: 0.9rem;
    flex-wrap: wrap;
    align-items: center;
    background: var(--control);
    border-radius: 0.75rem;
    margin-bottom: 1.5rem;
    padding: 1rem 1.2rem;
  }
  .missing p {
    flex: 1 1 18rem;
    font-size: 0.95rem;
    margin: 0;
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
    overflow: hidden;
    background: var(--control);
    aspect-ratio: 1;
    border-radius: 50%;
    margin-bottom: 0.55rem;
  }
  .avatar img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 22%;
  }
</style>
