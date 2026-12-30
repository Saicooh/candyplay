<script lang="ts">
  import { Pause, Play } from '@lucide/svelte'
  import { demoArt } from '../lib/example'
  import { clock, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Settings } from '../lib/settings'
  import { artwork, cached } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  let { prefs }: { prefs: Settings } = $props()
  let item = $derived(library.series[0]?.current)
  let anime = $derived(item && artwork.of(item))
  let title = $derived(anime?.title || item?.title || 'Frieren')
  let poster = $derived(
    item ? cached(anime?.poster) || item.sample?.poster || '/candy.svg' : demoArt.banner,
  )
  // Keep this line in sync with card() in discord/layout.rs.
  let line = $derived.by(() => {
    if (!item) return 'S2E6'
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
          <div class="activity-art">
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
            <!-- The same text for everybody, as the rest of the card. -->
            {#if prefs.discordInvite}<em>Join the room</em>{/if}
          </div>
        {:else}{t('settings.playback.discordNothing')}{/if}
      </div>
    </div>
  {/each}
</div>

<style>
  .states {
    display: grid;
    grid-template-columns: 1fr 1fr;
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
    display: flex;
    align-items: center;
    gap: 0.9rem;
    min-height: 6.6rem;
    padding: 0.85rem;
  }
  .box.empty {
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
    display: block;
    margin-top: 0.55rem;
    padding: 0.3rem 0.6rem;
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
