<script lang="ts">
  import { CheckCircle2, Clock3, Ellipsis, Eye, FolderX, TriangleAlert } from '@lucide/svelte'
  import { details } from '../commands/episodes'
  import { artwork } from '../state/artwork.svelte'
  import { clock, episodeName, progress, reached } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Tag } from '../lib/episodeTags'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import PlayButton from './PlayButton.svelte'
  import Still from './Still.svelte'
  let { m, now, slim, tag }: { m: Media; now: boolean; slim: boolean; tag?: Tag } = $props()
  let veiled = $derived(router.hidden(m))
  let name = $derived((!veiled && artwork.detail(m)?.title) || episodeName(m))
  let lost = $derived(library.unavailable(m))
  let running = $derived(started(m) && !m.watched)
  let state = $derived(
    library.offline(m)
      ? t('episode.offline')
      : lost
        ? t('episode.missing')
        : m.watched
          ? t('episode.watched')
          : m.omitted
            ? t('episode.omitted')
            : !running
              ? t('episode.pending')
              : m.position && m.duration
                ? reached(m)
                : t('episode.watching'),
  )
  let facts = $derived([
    ...(!lost && m.duration && !(running && m.position) ? [clock(m.duration)] : []),
    ...(m.variants ? [t('counts.versions', { n: m.variants.length })] : []),
  ])
</script>

{#snippet badge()}
  {#if tag}
    <span class={['episode-tag', tag]} title={tag === 'mixed' ? t('episode.mixedNote') : undefined}
      >{t(`episode.${tag}`)}</span
    >
  {/if}
{/snippet}
{#snippet picture()}
  {#if !veiled}<Still {m} />{/if}
  {#if running && m.duration && m.position}
    <div class="bar"><i style:width={progress(m) + '%'}></i></div>
  {/if}
{/snippet}
{#snippet ordinal()}<span class="ordinal">{String(m.episode).padStart(2, '0')}</span>{/snippet}
{#snippet status()}
  <p
    class={['status', { running, offline: lost, muted: !lost && !started(m) }]}
    title={veiled ? '' : m.path}
  >
    {#if library.offline(m)}<FolderX />{:else if lost}<TriangleAlert />{:else if m.watched}<CheckCircle2
      />{:else}<Clock3 />{/if}<span
      >{state}{#each facts as fact}<small>{' ' + fact}</small>{/each}</span
    >
  </p>
{/snippet}
{#snippet reveal()}
  {#if veiled && !lost && !m.sample}
    <button
      class="icon reveal-details"
      title={t('actions.reveal')}
      aria-label={t('actions.reveal') + ', ' + episodeName(m)}
      onclick={() => details(m)}
    >
      <Eye />
    </button>
  {/if}
{/snippet}
{#snippet options()}
  <button
    class="icon options-menu"
    aria-label={t('menus.ofEpisode', { episode: m.episode })}
    title={t('menus.episode')}
    aria-haspopup="menu"
    onclick={(e) => menu.open(e, { m })}
  >
    <Ellipsis />
  </button>
{/snippet}

<div class={['episode', slim ? 'slim' : 'tile', { now, veiled, lost, watched: m.watched }]}>
  {#if slim}
    {@render ordinal()}
    <div class="poster">{@render picture()}</div>
    <div>
      <h3 title={name}>{name}</h3>
      {@render badge()}
    </div>
    {@render status()}
    <PlayButton {m} cover="across" />
    {@render reveal()}
    {@render options()}
  {:else}
    <div class="poster">
      {@render picture()}
      {@render ordinal()}
      {@render badge()}
      <PlayButton {m} cover="image" />
      {@render reveal()}
    </div>
    <div class="about">
      <div class="grow">
        <h3 title={name}>{name}</h3>
        {@render status()}
      </div>
      {@render options()}
    </div>
  {/if}
</div>

<style>
  /* The intrinsic sizes estimate the height without padding so jumps to offscreen episodes land correctly. */
  .episode {
    min-width: 0;
    content-visibility: auto;
  }
  .tile {
    padding: 0.5rem;
    border-radius: 0.95rem;
    contain-intrinsic-size: auto 11rem;
  }
  .slim {
    position: relative;
    display: grid;
    grid-template-columns: 2.9rem 5.4rem minmax(0, 1fr) 13rem 10.2rem 2rem 2rem;
    align-items: center;
    column-gap: 0.9rem;
    padding: 0.35rem 0.5rem;
    border-radius: 0.6rem;
    contain-intrinsic-size: auto 3.04rem;
  }
  .slim:hover {
    background: color-mix(in srgb, var(--fg) 4%, transparent);
  }
  .now {
    background: color-mix(in srgb, var(--fg) 7%, var(--bg));
  }
  .poster {
    aspect-ratio: 16/9;
  }
  .poster :global(.thumb) {
    width: 100%;
    height: 100%;
    border-radius: 0;
  }
  .veiled .poster {
    background: linear-gradient(
      140deg,
      color-mix(in srgb, var(--art-color) 30%, var(--control)),
      color-mix(in srgb, var(--art-color) 9%, var(--control)) 75%
    );
  }
  .watched :global(.thumb) {
    filter: brightness(0.6);
    transition: filter 0.2s;
  }
  .watched:hover :global(.thumb) {
    filter: none;
  }
  .lost .poster {
    background: var(--control);
  }
  .slim .poster {
    border-radius: 0.4rem;
  }
  .ordinal {
    color: var(--muted);
    font-weight: 600;
    text-align: center;
  }
  .slim.now .ordinal {
    color: var(--accent);
  }
  .tile .ordinal {
    position: absolute;
    inset: auto 0 0;
    padding: 1.7rem 0.7rem 0.4rem;
    background: linear-gradient(transparent, #0b0b10b8);
    color: white;
    font-size: 1.2rem;
    font-weight: 700;
    line-height: 1.2;
    text-align: left;
  }
  .tile.veiled .ordinal {
    background: none;
    color: var(--secondary);
  }
  .episode-tag {
    --ink: color-mix(in srgb, var(--accent) 78%, var(--fg));
    display: inline-block;
    font-size: 0.86rem;
    font-weight: 600;
    line-height: 1.35;
    border-radius: 0.35rem;
    padding: 0.1rem 0.42rem;
    color: var(--ink);
    background: color-mix(in srgb, var(--ink) 13%, var(--bg));
  }
  .main {
    --ink: color-mix(in srgb, #35ba92 58%, var(--fg));
  }
  .recap {
    --ink: color-mix(in srgb, #5699ee 65%, var(--fg));
  }
  .mixed {
    --ink: color-mix(in srgb, #d99a2b 52%, var(--fg));
  }
  .tile .episode-tag {
    position: absolute;
    inset: 0.52rem auto auto 0.52rem;
  }
  .reveal-details,
  .options-menu {
    width: 2rem;
    height: 2rem;
  }
  /* Keep these buttons above the play button, which covers the whole row. */
  .slim .reveal-details,
  .slim .options-menu {
    position: relative;
  }
  .slim .reveal-details {
    grid-column: 6;
  }
  .slim .options-menu {
    grid-column: 7;
  }
  .tile .reveal-details {
    position: absolute;
    top: 0.3rem;
    right: 0.3rem;
  }
  .about {
    display: flex;
    align-items: start;
    gap: 0.3rem;
    padding: 0.55rem 0 0 0.2rem;
  }
  h3 {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
    white-space: normal;
    font-size: 1rem;
    line-height: 1.3;
  }
  .slim h3 {
    -webkit-line-clamp: 1;
    line-clamp: 1;
  }
  .status {
    width: auto;
    min-width: 0;
    gap: 0.4rem;
    font-size: 0.88rem;
  }
  .status span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  small {
    margin-inline-start: 0.45em;
    font-size: inherit;
    font-weight: 400;
    color: var(--muted);
  }
  .status :global(svg) {
    width: 0.95rem;
    flex: none;
  }
  .tile .status {
    margin-top: 0.2rem;
  }
  @media (max-width: 1040px) {
    .slim {
      grid-template-columns: 2.6rem 5.4rem minmax(0, 1fr) 10.5rem 2.6rem 2rem 2rem;
      column-gap: 0.6rem;
    }
  }
</style>
