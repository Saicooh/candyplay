<script lang="ts">
  import {
    Captions,
    Ellipsis,
    FolderSearch,
    GalleryVerticalEnd,
    Play,
    RefreshCw,
    SkipForward,
    Volume2,
  } from '@lucide/svelte'
  import { changeTracks } from '../commands/episodes'
  import { playOrLocate } from '../commands/playback.svelte'
  import { suggestion } from '../discovery/anime'
  import { clock, episodeName, progress, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { artwork } from '../state/artwork.svelte'
  import { hueOf, safeTotal } from '../lib/artwork'
  import { pick, trackLabel } from '../lib/tracks'
  import type { Series, Media } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  let { s, compact = false, featured }: { s: Series; compact?: boolean; featured?: Media } = $props()
  let m = $derived(featured ?? s.current)
  let next = $derived(!compact && suggestion(s, library.unavailable))
  let choice = $derived(library.choiceOf(m))
  let tracks = $derived(files.of(m)?.tracks ?? [])
  let audio = $derived(pick(tracks, 'audio', choice.audio, preferences.saved.audio))
  let sub = $derived(pick(tracks, 'sub', choice.sub, preferences.saved.subs))
  let meta = $derived(artwork.of(m))
  let tint = $derived(
    meta?.color?.match(/^#[a-f0-9]{6}$/i) ? meta.color : 'hsl(' + hueOf(m.title) + ' 52% 56%)',
  )
  let last = $derived(
    safeTotal(
      library.totalOf(s.title, m.season),
      meta?.episodes,
      s.items.filter((e) => e.season === m.season),
    ),
  )
  let nativeTitle = $derived(
    meta?.native && meta.native.toLocaleLowerCase() !== m.title.toLocaleLowerCase() ? meta.native : '',
  )
</script>

<section class={['hero banner', { compact }]} style:--art-color={tint}>
  <Artwork item={m} hero light={preferences.light} />
  <div class="copy">
    <div class="head">
      <Artwork item={m} role="logo" />
      <div class="wordmark">
        <h1 class={{ long: m.title.length > 28 }} title={m.title}>{m.title}</h1>
        {#if nativeTitle && !compact}<span>{nativeTitle}</span>{/if}
      </div>
      {#if compact && tracks.length}
        <div class="using">
          {#if audio}<span title={trackLabel(audio)}
              ><Volume2 size={17} />{trackLabel(audio).split(' · ')[0]}</span
            >{/if}
          <span title={sub ? trackLabel(sub) : ''}
            ><Captions size={17} />{sub ? trackLabel(sub).split(' · ')[0] : t('hero.noSubtitles')}</span
          >
        </div>
      {/if}
    </div>
    <h3>
      {#if m.season}<span>{seasonName(m.season)}</span>{/if}
      {compact && last && last >= m.episode
        ? t('hero.episodeOf', { episode: episodeName(m), total: last })
        : episodeName(m)}
    </h3>
    {#if !compact}
      <div class="timeline">
        {#if m.duration && !m.watched && m.position}
          <div class="bar"><i style:width={progress(m) + '%'}></i></div>
          {clock(m.position)}<span> /　{clock(m.duration)}</span>
        {:else}
          {t('counts.episodes', { n: s.items.length })}
          <span>{m.watched ? t('hero.watched', { n: s.items.length }) : t('hero.unwatched')}</span>
        {/if}
      </div>
    {/if}
    <div class="actions">
      <button class="btn primary" onclick={() => playOrLocate(m)}>
        {#if library.offline(m)}<RefreshCw />{t('actions.retry')}{:else if m.missing}<FolderSearch />{t(
            'actions.locate',
          )}{:else}<Play size={19} fill="currentColor" />{m.watched
            ? t('actions.again')
            : m.position
              ? compact
                ? t('hero.resumeAt', { time: clock(m.position) })
                : t('actions.resume')
              : t('actions.play')}{/if}
      </button>
      {#if next}
        <button
          class="btn square"
          title={t('library.nextEpisode') + ' · ' + episodeName(next)}
          aria-label={t('library.nextEpisode') + ' · ' + episodeName(next)}
          onclick={() => next && playOrLocate(next)}><SkipForward fill="currentColor" /></button
        >
      {/if}
      {#if !compact}<button data-series={s.title} class="btn" onclick={() => router.open(s)}>
          <GalleryVerticalEnd />{t('hero.episodes')}
        </button>
      {:else if !library.unavailable(m)}<button class="btn" onclick={() => changeTracks(m)}>
          <Captions />{t('actions.tracks')}
        </button>{/if}
      {#if compact}<button
          class="btn square"
          aria-label={t('menus.of', { title: s.title })}
          aria-haspopup="menu"
          title={t('menus.series')}
          onclick={(e) => menu.open(e, { series: { ...s, current: m } })}
        >
          <Ellipsis />
        </button>{/if}
    </div>
  </div>
</section>
