<script lang="ts">
  import { ChevronDown, Star } from '@lucide/svelte'
  import { countdown } from '../discovery/anime'
  import { load } from '../discovery/api'
  import { discovery, Resource } from '../discovery/state.svelte'
  import { seasonIds } from '../lib/activity'
  import { genre, shortFacts } from '../lib/artwork'
  import { decimal, t } from '../lib/i18n'
  import type { Media } from '../lib/types'
  import { artwork } from '../state/artwork.svelte'
  import { preferences } from '../state/preferences.svelte'
  let { m, open, toggle }: { m: Media; open: boolean; toggle: () => void } = $props()
  let meta = $derived(artwork.of(m))
  let id = $derived(seasonIds(meta).anilist)
  // The stored entry has no broadcast dates. If this request fails, only the date is missing.
  const feed = new Resource((signal) => {
    if (id && preferences.saved.metadata) return load('browse', { page: 1, ids: [id] }, signal)
  })
  let next = $derived(feed.data?.Page.media.find((a) => a.id === id)?.nextAiringEpisode)
</script>

{#if meta}
  <div class="about">
    {#if meta.score}
      <b><Star fill="currentColor" />{decimal(meta.score / 10, 1)}</b>
    {/if}
    {#each shortFacts(meta) as fact}<span>{fact}</span>{/each}
    {#if meta.genres.length}<span class="genres">{meta.genres.slice(0, 3).map(genre).join(', ')}</span
      >{/if}
    {#if next && next.airingAt * 1000 > discovery.now}
      <b
        >{t('format.episode', { n: next.episode })}
        <span>{countdown(next.airingAt, discovery.now)}</span></b
      >
    {/if}
    {#if meta.synopsis}
      <button class={{ expanded: open }} aria-expanded={open} onclick={toggle}
        >{t('series.synopsis')}<ChevronDown /></button
      >
    {/if}
  </div>
  {#if meta.synopsis}<p class={{ expanded: open }}>{meta.synopsis}</p>{/if}
{/if}

<style>
  .about {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.2rem 0.9rem;
    font-size: 0.93rem;
    line-height: 1.3;
  }
  .about span {
    opacity: 0.8;
  }
  .about b {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    font-weight: 600;
  }
  .about b span {
    font-weight: 400;
  }
  .about :global(svg) {
    width: 0.95rem;
    height: 0.95rem;
  }
  button {
    gap: 0.2rem;
    font-weight: 600;
  }
  button:hover {
    text-decoration: underline;
  }
  button :global(svg) {
    transition: transform 0.2s;
  }
  button.expanded :global(svg) {
    transform: rotate(180deg);
  }
  p {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font-size: 0.95rem;
    line-height: 1.45;
    color: inherit;
    opacity: 0.86;
    overflow-wrap: anywhere;
  }
  p.expanded {
    display: block;
    white-space: pre-line;
    user-select: text;
  }
  @media (max-width: 900px) {
    .genres {
      display: none;
    }
  }
  @media (max-height: 650px) {
    p:not(.expanded),
    .genres {
      display: none;
    }
  }
</style>
