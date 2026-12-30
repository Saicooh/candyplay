<script lang="ts">
  import {
    Ellipsis,
    Eye,
    FolderSearch,
    GalleryVerticalEnd,
    ListChecks,
    Play,
    RefreshCw,
    SkipForward,
  } from '@lucide/svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { details } from '../commands/episodes'
  import { suggestion } from '../discovery/anime'
  import { clock, episodeName, progress, seasonName, tag } from '../lib/format'
  import { t } from '../lib/i18n'
  import { artwork } from '../state/artwork.svelte'
  import { safeTotal, tintOf } from '../lib/artwork'
  import type { Series, Media } from '../lib/types'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  import { resize } from './motion'
  import SeriesFacts from './SeriesFacts.svelte'
  let { s, compact = false, featured }: { s: Series; compact?: boolean; featured?: Media } = $props()
  let m = $derived(featured ?? s.current)
  let open = $state(false)
  let banner: HTMLElement
  let copy: HTMLElement
  let next = $derived(!compact && !m.sample && suggestion(s, library.unavailable, library.seasonEnd))
  let nextLabel = $derived(next ? `${t('library.nextEpisode')} (${tag(next)})` : '')
  let meta = $derived(artwork.of(m))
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

<section
  bind:this={banner}
  class={['hero banner', { compact, told: compact && meta?.synopsis, expanded: compact && open }]}
  style:--art-color={tintOf(m.title, meta?.color)}
>
  <Artwork item={m} hero light={preferences.light} />
  <div class="copy" bind:this={copy}>
    <div class="head">
      <Artwork item={m} role="logo" />
      <div class="wordmark">
        <h1 class={{ long: m.title.length > 28 }} title={m.title}>{m.title}</h1>
        {#if nativeTitle && !compact}<span>{nativeTitle}</span>{/if}
      </div>
    </div>
    <h3>
      {#if m.season}<span>{seasonName(m.season)}</span>{/if}
      {compact && last && last >= m.episode
        ? t('hero.episodeOf', { episode: episodeName(m), total: last })
        : episodeName(m)}
    </h3>
    {#if compact}<SeriesFacts {m} {open} toggle={() => resize(banner, copy, () => (open = !open))} />
    {:else}
      <div class="timeline">
        {#if s.gap}
          {s.gap}
        {:else if m.duration && !m.watched && m.position}
          <div class="bar"><i style:width={progress(m) + '%'}></i></div>
          {clock(m.position)}<span> /　{clock(m.duration)}</span>
        {:else}
          {t('counts.episodes', { n: s.items.length })}
          <span>{m.watched ? t('hero.watched', { n: s.items.length }) : t('hero.unwatched')}</span>
        {/if}
      </div>
    {/if}
    <div class="actions">
      {#if m.sample}
        {#if compact}
          <button class="btn primary" onclick={() => details(m)}
            ><Eye />{t(router.hidden(m) ? 'actions.reveal' : 'menus.details')}</button
          >
        {:else}
          <button class="btn primary" data-series={s.title} onclick={() => router.open(s)}
            ><GalleryVerticalEnd />{t('hero.episodes')}</button
          >
        {/if}
      {:else if !compact && s.gap}
        <button class="btn primary" onclick={() => dialogs.show('gaps', { m })}
          ><FolderSearch />{t('one.gaps')}</button
        >
      {:else}
        <button class="btn primary" onclick={() => playOrLocate(m)}>
          {#if library.offline(m)}<RefreshCw />{t('actions.retry')}{:else if m.missing}<FolderSearch
            />{t('actions.locate')}{:else}<Play size={19} fill="currentColor" />{m.watched
              ? t('actions.again')
              : m.position
                ? compact
                  ? t('hero.resumeAt', { time: clock(m.position) })
                  : t('actions.resume')
                : t('actions.play')}{/if}
        </button>
      {/if}
      {#if next}
        <button
          class="btn square"
          title={nextLabel}
          aria-label={nextLabel}
          onclick={() => next && playOrLocate(next)}><SkipForward fill="currentColor" /></button
        >
      {/if}
      {#if !compact && !m.sample}<button
          data-series={s.title}
          class="btn"
          onclick={() => router.open(s)}
        >
          <GalleryVerticalEnd />{t('hero.episodes')}
        </button>{/if}
      {#if compact && native && m.id > 0 && m.season > 0}
        <button
          class="btn activity"
          title={t('dialogs.activity.title')}
          aria-label={t('dialogs.activity.title')}
          onclick={() => dialogs.show('activity', { m })}
        >
          <ListChecks /><span>{t('dialogs.activity.title')}</span>
        </button>
      {/if}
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

<style>
  .hero.compact .actions .btn.activity {
    min-width: 0;
    flex: none;
  }
  @media (max-width: 1060px) {
    .hero .actions .btn.activity {
      padding: 0;
      width: 2.78rem;
    }
    .activity span {
      display: none;
    }
  }
</style>
