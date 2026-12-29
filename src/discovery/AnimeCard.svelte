<script lang="ts">
  import { Bookmark, Library, Star } from '@lucide/svelte'
  import { hour } from '../lib/format'
  import { decimal, t } from '../lib/i18n'
  import { hueOf } from '../lib/artwork'
  import { fadeImage } from '../parts/fadeImage'
  import { dialogs } from '../state/dialogs.svelte'
  import { countdown, nameOf, premiere, type Card, type Airing } from './anime'
  import { discovery } from './state.svelte'
  let {
    anime,
    airing,
    rank,
    upcoming = false,
  }: { anime: Card; airing?: Airing; rank?: number; upcoming?: boolean } = $props()
  let title = $derived(nameOf(anime))
  let local = $derived(discovery.local.get(anime.id))
  let saved = $derived(discovery.planned.has(anime.id))
  let failed = $state('')
  let src = $derived(anime.coverImage.extraLarge)
</script>

<button class={['card', { airing: !!airing }]} onclick={() => dialogs.show('anime', { anime })} {title}>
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
    {#if local || saved}<span
        class="badge mark"
        aria-label={local ? t('places.library') : t('filters.pending')}
      >
        {#if local}<Library size={16} />{:else}<Bookmark size={16} fill="currentColor" />{/if}
      </span>{/if}
  </div>
  <div class="info reveal">
    <h3>{title}</h3>
    {#if airing}
      <p>{t('format.episode', { n: airing.episode })} · {hour(airing.airingAt * 1000)}</p>
      <p class={{ future: airing.airingAt * 1000 > discovery.now }}>
        {countdown(airing.airingAt, discovery.now)}
      </p>
    {/if}
    {#if upcoming}
      <p class="premiere">{premiere(anime, discovery.now)}</p>
    {:else}
      <p class="score">
        {#if anime.averageScore}<Star size={14} fill="currentColor" />{decimal(
            anime.averageScore / 10,
            1,
          )}{/if}
        {#if !airing || !anime.averageScore}
          {#if anime.averageScore}
            ·
          {/if}
          {anime.format === 'MOVIE'
            ? t('artwork.movie')
            : anime.format === 'TV_SHORT'
              ? t('artwork.short')
              : (anime.format ?? '')}
          {#if !airing && anime.status === 'RELEASING'}<span>· {t('discovery.airing')}</span>
          {:else if !airing && anime.startDate.year}
            · {anime.startDate.year}{/if}
        {/if}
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
  .future,
  .score span {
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
