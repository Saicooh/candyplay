<script lang="ts">
  import { Bookmark, Library, Star } from '@lucide/svelte'
  import { hour } from '../lib/format'
  import { t } from '../lib/i18n'
  import { formatLabel, hueOf } from '../lib/artwork'
  import { fadeImage } from '../parts/fadeImage'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  import { episodeAt } from '../lib/lists'
  import { countdown, nameOf, premiere, savedKey, scoreOf, type Card, type Airing } from './anime'
  import { discovery } from './state.svelte'
  let {
    anime,
    airing,
    rank,
    upcoming = false,
  }: { anime: Card; airing?: Airing; rank?: number; upcoming?: boolean } = $props()
  let title = $derived(nameOf(anime))
  let local = $derived(discovery.local.get(anime.id))
  let exact = $derived(airing && episodeAt(local, airing.episode))
  let ready = $derived(exact && !library.unavailable(exact))
  let saved = $derived(discovery.planned.has(savedKey(anime)))
  let failed = $state('')
  let src = $derived(anime.coverImage.extraLarge)
</script>

<button
  class={['card', { airing: !!airing }]}
  onclick={() => dialogs.show('anime', { anime, airing: airing?.episode })}
  oncontextmenu={() => native && dialogs.show('activity', { anime })}
  {title}
>
  <div class="poster">
    {#if src && src !== failed}
      <img
        alt=""
        {src}
        {@attach fadeImage(src)}
        loading="lazy"
        decoding="async"
        referrerpolicy="no-referrer"
        draggable="false"
        onerror={() => (failed = src ?? '')}
      />
    {:else}
      <span class="sky" style:--hue={hueOf(title)}
        ><span class="moon"></span><span class="ridge"></span></span
      >
    {/if}
    {#if rank}<span class="badge">#{rank}</span>{/if}
    {#if (airing ? ready : local) || saved}<span
        class="badge mark"
        aria-label={(airing ? ready : local) ? t('places.library') : t('filters.pending')}
      >
        {#if airing ? ready : local}<Library size={16} />{:else}<Bookmark
            size={16}
            fill="currentColor"
          />{/if}
      </span>{/if}
  </div>
  <div class="info reveal">
    <h3>{title}</h3>
    {#if airing}
      <p class="inline-facts">
        <span>{t('format.episode', { n: airing.episode })}</span>
        <time>{hour(airing.airingAt * 1000)}</time>
      </p>
      <p class={{ future: airing.airingAt * 1000 > discovery.now }}>
        {countdown(airing.airingAt, discovery.now)}
      </p>
      {#if local || (airing.airingAt * 1000 <= discovery.now && library.visible.length)}
        <p class={{ ready }}>
          {t(
            ready
              ? 'lists.available'
              : exact && library.offline(exact)
                ? 'episode.offline'
                : 'lists.noFile',
          )}
        </p>
      {/if}
    {/if}
    {#if upcoming}
      <p class="premiere">{premiere(anime, discovery.now)}</p>
    {:else}
      <p class="score inline-facts">
        {#if anime.averageScore}
          <span><Star size={14} fill="currentColor" />{scoreOf(anime)}</span>
        {/if}
        {#if anime.format && (!airing || !anime.averageScore)}<span>{formatLabel(anime.format)}</span
          >{/if}
        {#if !airing && anime.status === 'RELEASING'}<span class="future">{t('discovery.airing')}</span>
        {:else if !airing && anime.startDate.year}<span>{anime.startDate.year}</span>{/if}
      </p>
    {/if}
  </div>
</button>

<style>
  .info h3 {
    display: -webkit-box;
    white-space: normal;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    line-height: 1.28;
    overflow-wrap: anywhere;
    margin-bottom: 0.4rem;
  }
  .info .premiere {
    white-space: normal;
    text-wrap: balance;
  }
  time {
    color: var(--secondary);
    font-variant-numeric: tabular-nums;
  }
  .ready {
    color: var(--info);
  }
  .future {
    color: var(--accent);
  }
  .score :global(svg) {
    vertical-align: -0.12em;
    color: var(--accent);
    margin-right: 0.32rem;
    width: 0.92rem;
  }
  .mark {
    left: auto;
    right: 0.5rem;
    padding: 0.4rem;
  }
  .airing .mark {
    top: 0.35rem;
    right: 0.35rem;
  }
  .airing .score {
    margin-top: 0.55rem;
  }
</style>
