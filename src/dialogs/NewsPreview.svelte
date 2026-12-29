<script lang="ts">
  import { ArrowRight, Check, FileVideo, ListOrdered, Star } from '@lucide/svelte'
  import { artKey, demoArt, names } from '../lib/example'
  import { t } from '../lib/i18n'
  import type { Highlight } from '../lib/news'
  import Columns from '../parts/Columns.svelte'
  import { preferences } from '../state/preferences.svelte'

  let { name }: { name: Highlight } = $props()

  // Use the sample library so opening the preview never needs a connection or an account.
  const cover = (title: string) => `/art/${artKey(title)}.avif`
  const changes = [
    { title: names[0], service: 'AniList', before: 4, after: 7 },
    { title: names[2], service: 'MyAnimeList', before: 6, after: 9 },
    { title: names[5], service: 'AniList', before: 3, after: 5 },
  ]
  const scores = [0, 0, 1, 2, 4, 8, 16, 23, 14, 6].map((n, i) => ({ value: i + 1, n }))
</script>

{#if name === 'merge'}
  <div class="comparison">
    {#each changes as { title, service, before, after }}
      <div class="change">
        <div class="picture">
          <img src={cover(title)} alt="" />
          <strong>{title}</strong>
        </div>
        <span class="destination">
          <img src={service === 'AniList' ? '/anilist.png' : '/myanimelist.svg'} alt="" />
          {service}
        </span>
        <div class="difference">
          {t('artwork.episodes', { n: before })}
          <ArrowRight size={16} />
          <b>{t('artwork.episodes', { n: after })}</b>
        </div>
      </div>
    {/each}
  </div>
{:else if name === 'stats'}
  <div class="statistics">
    <Columns title={t('lists.scores')} bars={scores} numbered />
    <div class="favorites">
      {#each [names[1], names[3], names[4]] as title}
        <img src={cover(title)} alt="" />
      {/each}
      <span><Star fill="currentColor" size={16} />10</span>
    </div>
  </div>
{:else if name === 'watched'}
  <div class="banner season-preview">
    <img class="feature" src={preferences.light ? demoArt.day : demoArt.banner} alt="" />
    <img class="logo" src={demoArt.logo} alt="" />
    <strong>{t('format.season', { n: 2 })}</strong>
    <div class="episodes-preview">
      {#each [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] as n}
        <span class={{ seen: n <= 6 }} style:--step={n}>
          {#if n < 6}<Check size={16} />{:else}{n}{/if}
          {#if n === 6}<b>{t('menus.watchedThrough')}</b>{/if}
        </span>
      {/each}
    </div>
  </div>
{:else}
  <div class="identify-preview">
    <div class="picture">
      <img src={cover(names[8])} alt="" />
    </div>
    <div>
      <h3><ListOrdered />{t('identify.many.order')}</h3>
      {#each [7, 8, 9] as n}
        <div class="assignment">
          <FileVideo size={18} />
          {t('example.file', { season: '01', episode: '0' + n })}.mkv
          <ArrowRight size={16} />
          <b>{t('format.episode', { n })}</b>
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .comparison,
  .statistics,
  .identify-preview {
    display: grid;
    height: 100%;
    padding: min(7cqh, 4cqw);
    gap: 3cqw;
  }
  .comparison {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .change {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto auto;
    gap: 1.5cqh;
    min-height: 0;
  }
  .picture,
  .favorites img {
    position: relative;
    overflow: hidden;
    border-radius: 0.7rem;
    box-shadow: 0 0.5rem 1.25rem #0002;
  }
  .picture img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 28%;
  }
  .picture strong {
    position: absolute;
    inset: auto 0 0;
    padding: 2rem 0.8rem 0.65rem;
    color: white;
    background: linear-gradient(transparent, #05040afb);
  }
  .destination,
  .difference,
  .assignment,
  h3 {
    display: flex;
    align-items: center;
    gap: 0.55rem;
  }
  .destination {
    margin-top: 1.5cqh;
    font-weight: 600;
  }
  .destination img {
    width: 1.45rem;
    border-radius: 0.3rem;
  }
  .difference,
  .assignment {
    color: var(--secondary);
    font-variant-numeric: tabular-nums;
  }
  .difference b,
  .assignment b {
    color: var(--info);
  }
  .statistics {
    grid-template-columns: 55% 1fr;
    align-items: center;
    padding-inline: 6cqw;
  }
  .statistics :global(section) {
    height: 100%;
  }
  .statistics :global(ul) {
    min-height: 0;
    margin-top: 2cqh;
  }
  .statistics :global(p) {
    display: none;
  }
  .favorites {
    position: relative;
    height: min(60cqh, 31cqw);
    aspect-ratio: 0.7;
    justify-self: center;
  }
  .favorites img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    box-shadow: 0 0.55rem 1.5rem #0005;
  }
  .favorites img:first-child {
    transform: translate(-25%, -6%) rotate(-14deg);
  }
  .favorites img:nth-child(2) {
    transform: translate(25%, -6%) rotate(14deg);
  }
  .favorites span {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    position: absolute;
    bottom: 0.5rem;
    right: 0.5rem;
    padding: 0.2rem 0.55rem;
    border-radius: 0.45rem;
    background: #101016eb;
    color: white;
    font-weight: 600;
  }
  .favorites :global(svg) {
    color: #ffcc65;
  }
  .season-preview {
    display: grid;
    align-content: end;
    height: 100%;
    padding: min(5cqw, 10cqh);
    border-radius: 0;
    color: white;
  }
  .season-preview .feature {
    width: 79%;
    right: -8%;
    object-position: 50% 22%;
  }
  .season-preview::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(transparent 30%, #080713ee);
  }
  .logo {
    position: absolute;
    top: 15%;
    left: 5%;
    width: min(34cqw, 70cqh);
  }
  :global(.light) .logo {
    filter: brightness(0.2);
  }
  .episodes-preview {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 1cqw;
    margin-top: 0.7rem;
  }
  .episodes-preview span {
    display: grid;
    place-items: center;
    position: relative;
    height: min(2.55rem, 16cqh);
    border-radius: 0.45rem;
    background: #ffffff26;
    font-weight: 600;
  }
  .episodes-preview .seen {
    background: var(--pink);
    color: #19181f;
  }
  .episodes-preview b {
    position: absolute;
    bottom: calc(100% + 0.85rem);
    padding: 0.45rem 0.85rem;
    border-radius: 0.5rem;
    white-space: nowrap;
    color: var(--fg);
    background: var(--panel);
    font-size: 0.93rem;
  }
  .episodes-preview b::after {
    content: '';
    position: absolute;
    left: 50%;
    top: 100%;
    transform: translateX(-50%);
    border: 0.45rem solid transparent;
    border-top-color: var(--panel);
  }
  .identify-preview {
    align-items: center;
    justify-content: center;
    grid-template-columns: auto minmax(max-content, 52%);
    gap: 6cqw;
  }
  .identify-preview .picture {
    height: min(75cqh, 40cqw);
    aspect-ratio: 0.7;
  }
  h3 {
    margin-bottom: 3cqh;
  }
  h3 :global(svg) {
    color: var(--accent);
  }
  .assignment {
    padding-block: min(0.95rem, 3cqh);
  }
  .assignment + .assignment {
    border-top: 1px solid var(--line);
  }
  .assignment :global(svg:last-of-type) {
    margin-inline: auto;
  }
  @media (prefers-reduced-motion: no-preference) {
    .change,
    .assignment {
      animation: appear 0.35s ease-out backwards;
    }
    .change:nth-child(2),
    .assignment:nth-of-type(2) {
      animation-delay: 0.08s;
    }
    .change:nth-child(3),
    .assignment:nth-of-type(3) {
      animation-delay: 0.16s;
    }
    .statistics :global(.column i),
    .episodes-preview .seen {
      animation: grow 0.55s ease-out backwards;
      transform-origin: bottom;
    }
    .episodes-preview .seen {
      animation-delay: calc(var(--step) * 0.07s);
    }
  }
  @keyframes grow {
    from {
      transform: scaleY(0);
    }
  }
</style>
