<script lang="ts">
  import { Pause, Play } from '@lucide/svelte'
  import { showcase } from '../lib/example'
  import { clock, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Settings } from '../lib/settings'
  import { artwork, cached } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  let { prefs }: { prefs: Settings } = $props()
  let item = $derived(library.series[0]?.current)
  let anime = $derived(item && artwork.of(item))
  let title = $derived(anime?.title || item?.title || showcase(25).title)
  let button = $derived.by(() => {
    if (prefs.discordInvite) return t('settings.playback.discordJoin')
    const source = anime?.selection.source
    if (source === 'tv' || source === 'movie') return 'View on TMDB'
    if (item && source !== 'anilist') return ''
    if (prefs.discordCatalog !== 'mal') return 'View on AniList'
    const mal = anime?.malId
    return !item || (mal && Number.isSafeInteger(mal) && mal > 0) ? 'View on MyAnimeList' : ''
  })
  let poster = $derived(
    item ? cached(anime?.poster) || item.sample?.poster || '/candy.svg' : showcase(25).poster,
  )
  // Keep this line in sync with card() in discord/layout.rs.
  let line = $derived.by(() => {
    if (!item) return 'S1E6'
    if (anime?.format === 'MOVIE') return String(anime.year ?? '')
    const known = item.watched || item.position > 0 || !prefs.spoilers
    const name = known && artwork.detail(item)?.title
    return `S${item.season}E${item.episode}` + (name ? `: ${name}` : '')
  })
  let cards = $derived([
    { label: t('settings.playback.discordPlaying'), paused: false, shown: prefs.discord },
    {
      label: t('settings.playback.discordPaused'),
      paused: true,
      shown: prefs.discord && !prefs.discordHidePaused,
    },
  ])
</script>

<div class="states">
  {#each cards as { label, paused, shown }}
    <div>
      <small>{label}</small>
      <div class={['box', { empty: !shown }]}>
        {#if shown}
          <div class={['activity-art', { paused }]}>
            <img src={poster} alt="" />
            <i>
              {#if paused}<Pause fill="currentColor" stroke="none" />
              {:else}<Play fill="currentColor" stroke="none" />{/if}
            </i>
          </div>
          <div class="activity-text">
            <b>{title}</b>
            <span>{line}</span>
            {#if !paused}
              <div class="time">
                {item?.duration ? clock(item.position) : '08:14'}
                <div class="bar">
                  <i style:width={item?.duration ? progress(item) + '%' : '34.8%'}></i>
                </div>
                {item?.duration ? clock(item.duration) : '23:40'}
              </div>
            {/if}
          </div>
          {#if button}<em>{button}</em>{/if}
        {:else}{t('settings.playback.discordNothing')}{/if}
      </div>
    </div>
  {/each}
</div>

<style>
  .states {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(13rem, 100%), 1fr));
    gap: 1rem;
  }
  .states > div {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    min-width: 0;
  }
  .box {
    flex: 1;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 0.75rem;
    min-height: 6.6rem;
    padding: 0.85rem;
  }
  .box.empty {
    display: flex;
    justify-content: center;
    color: var(--muted);
    background: transparent;
    border-style: dashed;
  }
  .activity-art {
    position: relative;
    flex: none;
  }
  .activity-art img {
    display: block;
    width: 4.6rem;
    height: 4.6rem;
    object-fit: cover;
    border-radius: 0.5rem;
  }
  .activity-art.paused img {
    filter: brightness(0.72);
  }
  .activity-art i {
    position: absolute;
    right: -0.35rem;
    bottom: -0.35rem;
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: 50%;
    color: var(--bg);
    background: var(--fg);
    box-shadow: 0 0 0 3px var(--panel);
  }
  .activity-art :global(svg) {
    width: 0.75rem;
    height: 0.75rem;
  }
  .activity-text {
    flex: 1;
    min-width: 0;
    font-size: 0.92rem;
  }
  b,
  span {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  b {
    font-size: 1rem;
    font-weight: 600;
  }
  span {
    color: var(--secondary);
  }
  em {
    grid-column: 1 / -1;
    align-self: end;
    display: block;
    padding: 0.3rem 0.25rem;
    overflow: hidden;
    font-size: 0.82rem;
    font-style: normal;
    text-align: center;
    white-space: nowrap;
    text-overflow: ellipsis;
    background: var(--hover);
    border-radius: 0.4rem;
  }
  .time {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.5rem;
    color: var(--muted);
    font-size: 0.78rem;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    flex: 1;
    width: auto;
    min-width: 0;
  }
  .bar i {
    background: var(--info);
  }
</style>
