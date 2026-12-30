<script lang="ts">
  import { FastForward, FolderSearch, LoaderCircle, Pause, Play, Users } from '@lucide/svelte'
  import { locate } from '../commands/episodes'
  import { playback } from '../commands/playback.svelte'
  import { findFile, join } from '../commands/room.svelte'
  import { load } from '../discovery/api'
  import { Resource } from '../discovery/state.svelte'
  import { hueOf, tintOf } from '../lib/artwork'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { locale, t } from '../lib/i18n'
  import { reactions } from '../lib/rooms'
  import { key } from '../lib/titles'
  import Artwork from '../parts/Artwork.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'

  let view = $derived(room.view!)
  let episode = $derived(view.episode)
  let copy = $derived(room.copy)
  let lost = $derived(view.status === 'lost')
  let host = $derived(room.nameOf(view.host))
  /** The episode in this library, or another one of the same season to show its picture. */
  let m = $derived(
    copy?.media ??
      (episode &&
        library.titles.exact(key(episode.title))?.items.find((m) => m.season === episode.season)),
  )
  let anilist = $derived(!m && preferences.saved.metadata ? episode?.anilist : undefined)
  const card = new Resource((signal) => (anilist ? load('detail', { id: anilist }, signal) : undefined))
  let picture = $derived(card.data?.Media.bannerImage ?? card.data?.Media.coverImage.extraLarge)

  let watched = $derived(view.people.some((p) => p.here && p.player !== 'away'))
  let starts = $derived(room.unstarted && view.can)
  /** Covers to choose from, while there is no episode. */
  let covers = $derived(
    episode ? [] : library.visible.filter((s) => s.status !== 'finished').slice(0, 4),
  )
  let mood = $derived.by(() => {
    if (lost) return t('room.mood.lost')
    if (view.check) {
      const here = view.people.filter((p) => p.here)
      const ready = here.filter((p) => p.prepared)
      return t('room.mood.ready', { n: ready.length, total: here.length })
    }
    if (view.phase === 'waiting') {
      const names = view.waiting.filter((id) => id !== view.me).map(room.nameOf)
      if (names.length > 3) return t('room.mood.waitingMany', { n: names.length })
      return names.length
        ? t('room.mood.waiting', { names: new Intl.ListFormat(locale).format(names) })
        : t('room.mood.starting')
    }
    if (view.phase === 'playing') return t('room.mood.playing', { time: clock(room.position) })
    return room.unstarted
      ? t('room.mood.untouched')
      : t('room.mood.paused', { time: clock(room.position) })
  })
  let going = $derived(view.phase !== 'paused')
  let switching = $derived(t(going ? 'room.action.pause' : 'room.action.play'))
  let action = $derived.by(() => {
    if (view.check) return t('room.action.ready')
    if (starts) return t('room.action.start')
    return t(room.visited === room.n ? 'room.action.back' : 'room.action.join')
  })
</script>

<section
  class="hero banner"
  style:--art-color={episode
    ? tintOf(episode.title, (m && artwork.of(m)?.color) || undefined)
    : room.color}
>
  {#if m}<Artwork item={m} hero light={preferences.light} />
  {:else if picture}<img class="feature" src={picture} alt="" referrerpolicy="no-referrer" />
  {:else if covers.length}
    <div class="fan" aria-hidden="true">
      {#each covers as s (s.title)}<div class="poster"><Artwork item={s.current} /></div>{/each}
    </div>
  {:else}
    <span class="feature sky" style:--hue={hueOf(episode?.title ?? view.code)}>
      <span class="moon"></span><span class="ridge"></span>
    </span>
  {/if}
  <div class="copy">
    {#if episode}
      <div class="head">
        {#if m}<Artwork item={m} role="logo" />{/if}
        <div class="wordmark">
          <h1 class={{ long: episode.title.length > 28 }} title={episode.title}>{episode.title}</h1>
        </div>
      </div>
      <h3>
        {#if episode.season}<span>{seasonName(episode.season)}</span>{/if}{episodeName(episode)}
      </h3>
      <div class="now">
        <!-- The clock would make a screen reader talk all the time. -->
        <p class={['mood', { lost }]} role={view.phase === 'playing' ? undefined : 'status'}>
          {#if lost || view.phase === 'waiting'}<LoaderCircle />
          {:else if view.phase === 'playing'}<i></i>{/if}{mood}
        </p>
        {#if episode.duration}
          <div class="timeline">
            <div class="bar">
              <i style:width="{(room.position / episode.duration) * 100}%"></i>
            </div>
            <span>{clock(episode.duration)}</span>
          </div>
        {/if}
      </div>
      <div class="actions">
        {#if room.looking}
          <button class="btn primary" disabled><LoaderCircle />{t('room.action.looking')}</button>
        {:else if !copy}
          <button class="btn primary" onclick={findFile}><FolderSearch />{t('room.action.find')}</button>
        {:else if !room.ready}
          <button class="btn primary" onclick={() => locate(copy.media)}
            ><FolderSearch />{t('actions.locate')}</button
          >
        {:else if room.due || playback.room}
          <button class="btn primary" disabled><LoaderCircle />{t('room.action.opening')}</button>
        {:else}
          <button class="btn primary" disabled={lost} onclick={join}
            ><Play size={19} fill="currentColor" />{action}</button
          >
        {/if}
        {#if watched && view.can && !lost && !view.check && !(starts && room.ready)}
          <button
            class={['btn', { square: going }]}
            title={switching}
            aria-label={switching}
            onclick={() => room.send({ type: going ? 'pause' : 'play' })}
          >
            {#if going}<Pause fill="currentColor" />{:else}<Users />{switching}{/if}
          </button>
        {/if}
        {#if room.hosting && !lost && watched && ((view.phase === 'waiting' && view.waiting.length) || view.check)}
          <button
            class="btn"
            onclick={() => room.send({ type: view.phase === 'waiting' ? 'force' : 'play' })}
            ><FastForward />{t('room.action.force')}</button
          >
        {/if}
      </div>
    {:else}
      <div class="nothing">
        <h1>{t('room.idle.title')}</h1>
        <p role="status">
          {#if lost}{mood}
          {:else if view.can}{t(library.visible.length ? 'room.idle.choose' : 'room.idle.empty')}
          {:else}{t('room.idle.wait', { host })}{/if}
        </p>
      </div>
    {/if}
  </div>
  {#each room.floating as { key, said } (key)}
    {#if said?.react}
      <span class="float" style:--at="{(key * 37) % 60}%" aria-hidden="true"
        >{reactions[said.react]}<small>{said.name}</small></span
      >
    {/if}
  {/each}
</section>
{#if episode && !room.looking}
  {#if !copy}<p class="note">{t('room.note.missing')}</p>
  {:else if !room.ready}<p class="note">{t('room.note.unavailable')}</p>
  {:else if !copy.same}<p class="note">{t('room.note.different')}</p>{/if}
{/if}

<style>
  .hero {
    height: clamp(16.5rem, min(24vw, 38vh), 24rem);
  }
  .hero .copy {
    max-width: 62%;
  }
  .hero h1 {
    padding-bottom: 0.14em;
    font-size: 2.2rem;
  }
  .fan {
    position: absolute;
    inset: 0 4% 0 auto;
    z-index: -1;
    display: flex;
    align-items: center;
  }
  .fan .poster {
    height: 66%;
    margin-left: -3.6rem;
    box-shadow: 0 0.6rem 2rem #0006;
    rotate: calc((var(--i) - 1.5) * 5deg);
    translate: 0 calc((var(--i) - 1.5) * (var(--i) - 1.5) * 0.5rem);
  }
  .fan .poster:nth-child(1) {
    --i: 0;
  }
  .fan .poster:nth-child(2) {
    --i: 1;
  }
  .fan .poster:nth-child(3) {
    --i: 2;
  }
  .fan .poster:nth-child(4) {
    --i: 3;
  }
  .now {
    display: grid;
    gap: 0.6rem;
  }
  .mood {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    color: inherit;
    font-size: 1.12rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .mood.lost {
    color: var(--alert);
  }
  .mood i {
    width: 0.6rem;
    height: 0.6rem;
    border-radius: 50%;
    background: var(--info);
  }
  .copy :global(.lucide-loader-circle) {
    animation: spin 1s linear infinite;
  }
  .timeline .bar {
    width: min(19rem, 34vw);
  }
  .timeline .bar i {
    transition: width 0.5s linear;
  }
  .nothing {
    margin-block: auto;
  }
  .nothing p {
    margin-top: 0.7rem;
    color: inherit;
    font-size: 1.1rem;
    opacity: 0.85;
  }
  .btn[disabled] {
    opacity: 0.75;
  }
  .note {
    display: flex;
    margin-top: 0.8rem;
    color: var(--alert);
  }
  .float {
    position: absolute;
    right: calc(4% + var(--at) * 0.6);
    bottom: 8%;
    display: grid;
    justify-items: center;
    font-size: 2.3rem;
    line-height: 1.1;
    pointer-events: none;
  }
  .float small {
    padding: 0.05rem 0.5rem;
    border-radius: 1rem;
    background: #121118b3;
    color: white;
    font-size: 0.78rem;
  }
  @media (prefers-reduced-motion: no-preference) {
    .float {
      animation: rise 2.6s ease-out forwards;
    }
    @keyframes rise {
      0% {
        opacity: 0;
        transform: translateY(1.5rem) scale(0.6);
      }
      14% {
        opacity: 1;
        transform: none;
      }
      70% {
        opacity: 1;
      }
      100% {
        opacity: 0;
        transform: translateY(-9rem);
      }
    }
  }
  @media (min-width: 901px) and (max-width: 1200px) {
    .fan .poster:nth-child(4) {
      display: none;
    }
    .nothing {
      max-width: 15rem;
    }
  }
  @media (max-width: 900px) {
    .hero {
      height: 16rem;
    }
    .hero .copy {
      max-width: 72%;
    }
    .hero h1 {
      font-size: 1.9rem;
    }
    .hero .copy {
      height: 82%;
    }
    .head:has(:global(.show-logo)) {
      height: 28%;
    }
    .now {
      gap: 0.35rem;
    }
    .fan .poster {
      height: 62%;
      margin-left: -2.4rem;
    }
  }
</style>
