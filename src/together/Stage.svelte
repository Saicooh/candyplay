<script lang="ts">
  import { FastForward, FolderSearch, ListVideo, LoaderCircle, Play } from '@lucide/svelte'
  import { locate } from '../commands/episodes'
  import { playback } from '../commands/playback.svelte'
  import { findFile, join } from '../commands/room.svelte'
  import { load } from '../discovery/api'
  import { Resource } from '../discovery/state.svelte'
  import { hueOf, tintOf } from '../lib/artwork'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { locale, t } from '../lib/i18n'
  import { key } from '../lib/titles'
  import Artwork from '../parts/Artwork.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'

  /** Undefined for whoever can't choose what to watch. */
  let { change }: { change?: () => void } = $props()
  let view = $derived(room.view!)
  let episode = $derived(view.episode!)
  let copy = $derived(room.copy)
  let lost = $derived(view.status === 'lost')
  /** The episode in this library, or another one of the same season to show its picture. */
  let m = $derived(
    copy?.media ??
      library.titles.exact(key(episode.title))?.items.find((m) => m.season === episode.season),
  )
  let anilist = $derived(!m && preferences.saved.metadata ? episode.anilist : undefined)
  const card = new Resource((signal) => (anilist ? load('detail', { id: anilist }, signal) : undefined))
  let picture = $derived(card.data?.Media.bannerImage ?? card.data?.Media.coverImage.extraLarge)

  let watched = $derived(view.people.some((p) => p.here && p.player !== 'away'))
  let starts = $derived(room.unstarted && view.can)
  let mood = $derived.by(() => {
    if (view.returning?.length) {
      const names = view.returning.map(room.nameOf)
      return names.length > 3
        ? t('room.mood.waitingMany', { n: names.length })
        : t('room.mood.waiting', { names: new Intl.ListFormat(locale).format(names) })
    }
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
  let action = $derived.by(() => {
    if (view.check) return t('room.action.ready')
    if (starts) return t('room.action.start')
    return t(room.visited === room.n ? 'room.action.back' : 'room.action.join')
  })
  let note = $derived.by(() => {
    if (room.looking) return ''
    if (!copy) return t('room.note.missing')
    if (!room.ready) return t('room.note.unavailable')
    return copy.same ? '' : t('room.note.different')
  })
</script>

<section
  class="hero banner"
  style:--art-color={tintOf(episode.title, (m && artwork.of(m)?.color) || undefined)}
>
  {#if m}<Artwork item={m} hero light={preferences.light} />
  {:else if picture}<img class="feature" src={picture} alt="" referrerpolicy="no-referrer" />
  {:else}
    <span class="feature sky" style:--hue={hueOf(episode.title)}>
      <span class="moon"></span><span class="ridge"></span>
    </span>
  {/if}
  <div class="copy">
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
      {#if note}<p class="note">{note}</p>
      {:else if !lost}
        <!-- The clock would make a screen reader talk all the time. -->
        <p class="mood" role={view.phase === 'playing' ? undefined : 'status'}>
          {#if view.phase === 'waiting'}<LoaderCircle />
          {:else if view.phase === 'playing'}<i></i>{/if}{mood}
        </p>
      {/if}
      {#if episode.duration && !(note && !copy)}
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
      {#if view.can && !lost && view.returning?.length}
        <button class="btn" onclick={() => room.send({ type: 'play' })}>
          <FastForward />{t('room.breaks.continue')}
        </button>
      {:else if room.hosting && !lost && watched && ((view.phase === 'waiting' && view.waiting.length) || view.check)}
        <button
          class="btn"
          onclick={() => room.send({ type: view.phase === 'waiting' ? 'force' : 'play' })}
          ><FastForward />{t('room.action.force')}</button
        >
      {:else if change}
        <button class="btn" onclick={change}><ListVideo />{t('room.change')}</button>
      {/if}
    </div>
  </div>
</section>

<style>
  .hero {
    flex: 1;
    height: auto;
    min-height: 17rem;
    max-height: 42rem;
  }
  .hero .copy {
    align-self: stretch;
    justify-content: center;
    gap: clamp(0.8rem, 2.6vh, 1.7rem);
    height: auto;
    margin-block: 1.4rem;
    max-width: 58%;
  }
  .hero h1 {
    padding-bottom: 0.14em;
    font-size: 2.2rem;
  }
  .head:has(:global(.show-logo)) {
    height: clamp(3.6rem, 15vh, 7.5rem);
  }
  .now {
    display: grid;
    gap: 0.6rem;
  }
  .mood,
  .note {
    color: inherit;
    font-size: 1.12rem;
    font-weight: 600;
  }
  .mood {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    font-variant-numeric: tabular-nums;
  }
  .note {
    max-width: 30rem;
    font-size: 1.02rem;
    text-wrap: pretty;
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
  .btn[disabled] {
    opacity: 0.75;
  }
  @media (max-width: 900px) {
    .hero .copy {
      gap: 0.75rem;
      max-width: 80%;
    }
    .hero h1 {
      font-size: 1.9rem;
    }
    .now {
      gap: 0.35rem;
    }
  }
</style>
