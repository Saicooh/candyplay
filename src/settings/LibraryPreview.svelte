<script lang="ts">
  import { CheckCircle2, Clock3, EyeOff, Play } from '@lucide/svelte'
  import { backdrop, example } from '../lib/example'
  import { clock, episodeName, progress, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Settings } from '../lib/settings'
  import type { Media } from '../lib/types'
  import Artwork from '../parts/Artwork.svelte'
  import { preferences } from '../state/preferences.svelte'
  let { prefs }: { prefs: Settings } = $props()
  const show = backdrop(5)
  const items = example()
    .items.filter((m) => m.title === show.title && m.episode! >= 6 && m.episode! <= 8)
    .map((m) => ({
      // Always in progress at episode 7, whichever series it is today.
      ...m,
      missing: false,
      watched: m.episode === 6,
      position: [1420, 494, 0][m.episode! - 6],
    }))
  const still = (m: Media) => show.frames.get(m.episode!) ?? show.day
  const current = items[1]
  // Without online info, the app falls back to a video frame and then to a drawn background.
  const bare = $derived(
    prefs.thumbs === 'never'
      ? undefined
      : { poster: '', banner: still(current), day: still(current), aliases: [] },
  )
  const dress = (m: Media): Media => (prefs.metadata ? m : { ...m, sample: bare })
  let series = $derived(dress(current))
  let episodes = $derived(
    items.map((m) => {
      const veiled = m.position === 0 && prefs.spoilers
      return {
        m: dress(m),
        veiled,
        frame: prefs.thumbs === 'never' ? '' : still(m),
        title: (!veiled && prefs.metadata && m.sample?.detail?.title) || episodeName(m),
      }
    }),
  )
</script>

<div class="page" aria-hidden="true">
  <div class="banner">
    {#key series}<Artwork item={series} hero light={preferences.light} />{/key}
    <div class="intro">
      {#if prefs.metadata && current.sample?.logo}<img src={current.sample.logo} alt="" />{:else}<strong
          >{current.title}</strong
        >{/if}
      <p>
        <span>{seasonName(current.season)}</span>
        {t('hero.episodeOf', {
          episode: episodeName(current),
          total: 10,
        })}
      </p>
      <span class="btn primary">
        <Play size={17} fill="currentColor" />{t('hero.resumeAt', { time: clock(current.position) })}
      </span>
    </div>
  </div>
  <div class="episodes-row">
    {#each episodes as { m, veiled, frame, title } (m.id)}
      <div>
        <div class="thumb">
          {#if veiled}<EyeOff />
          {:else if frame}<img src={frame} alt="" />
          {:else}{#key m}<Artwork item={m} />{/key}{/if}
          {#if m.position && !m.watched}<div class="bar">
              <i style:width={progress(m) + '%'}></i>
            </div>{/if}
        </div>
        <b>{title}</b>
        <small class={{ watched: m.watched }}>
          {#if m.watched}<CheckCircle2 size={15} />{t('episode.watched')}
          {:else}<Clock3 size={15} />{t(m.position ? 'episode.watching' : 'episode.pending')}{/if}
        </small>
      </div>
    {/each}
  </div>
</div>

<style>
  .page {
    container-type: inline-size;
    overflow: hidden;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 0.9rem;
  }
  .banner {
    aspect-ratio: 2.35;
    border-radius: 0;
  }
  .banner :global(.feature) {
    width: 72%;
    mask-image: linear-gradient(90deg, transparent 8%, #000 45%);
  }
  .intro {
    width: 46%;
    padding-left: 4cqw;
  }
  .intro img {
    display: block;
    max-width: 100%;
    max-height: 13cqw;
    object-fit: contain;
    object-position: 0 50%;
  }
  :global(.light) .intro img {
    filter: brightness(0.15);
  }
  strong {
    font-size: clamp(1.6rem, 6cqw, 3rem);
    letter-spacing: -0.04em;
    line-height: 1.1;
  }
  p {
    margin: 2.4cqw 0;
    font-weight: 600;
    white-space: nowrap;
    color: var(--fg);
  }
  p span {
    margin-inline-end: 0.65em;
    font-weight: 400;
    opacity: 0.8;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    pointer-events: none;
  }
  .episodes-row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1rem;
    padding: 1.1rem 1.15rem 1.2rem;
  }
  .thumb {
    position: relative;
    width: 100%;
    margin-bottom: 0.7rem;
  }
  .thumb .bar {
    position: absolute;
    inset: auto 0.6rem 0.55rem;
    width: auto;
    color: white;
    background: #fff5;
  }
  b {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-weight: 600;
  }
  small {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    margin-top: 0.15rem;
  }
  .watched {
    color: var(--info);
  }
  @container (max-width: 34rem) {
    p {
      font-size: 0.85rem;
    }
    .btn {
      min-height: 2.2rem;
      padding: 0 0.8rem;
      font-size: 0.85rem;
    }
  }
</style>
