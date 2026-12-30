<script lang="ts">
  import { Ellipsis, FolderSearch, FolderX, Play, GalleryVerticalEnd } from '@lucide/svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { description, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import Still from './Still.svelte'
  let { s }: { s: Series } = $props()
  let m = $derived(s.current)
  let action = $derived<'retry' | 'locate' | 'resume' | 'play'>(
    library.offline(m) ? 'retry' : m.missing ? 'locate' : m.position ? 'resume' : 'play',
  )
</script>

<div class="resume">
  <button
    class="card"
    data-media={m.id}
    aria-label={s.gap
      ? s.title + ' · ' + s.gap
      : m.sample
        ? s.title + ' · ' + t('hero.episodes')
        : t(`library.action.${action}`, { title: s.title })}
    onclick={() => (s.gap ? dialogs.show('gaps', { m }) : m.sample ? router.open(s) : playOrLocate(m))}
  >
    <div class="poster">
      <Still {m} hidden={router.hidden(m)} />
      {#if s.gap}
        <span class="badge"><FolderSearch size={15} />{t('one.gaps')}</span>
      {:else if library.unavailable(m)}
        <span class="badge"
          ><FolderX size={15} />{t(library.offline(m) ? 'episode.offline' : 'actions.locate')}</span
        >
      {:else if m.sample}
        <span class="play"><GalleryVerticalEnd size={18} /></span>
      {:else}
        <span class="play"><Play fill="currentColor" size={18} /></span>
      {/if}
      {#if m.duration && m.position}<div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
    </div>
  </button>
  <button class="info" data-series={s.title} onclick={() => router.open(s)} title={t('hero.episodes')}>
    <h3 title={s.title}>{s.title}</h3>
    <p class="progress-note">
      {#each description(s) as part}<span>{part}</span>{/each}
    </p>
  </button>
  <button
    class="icon"
    title={t('menus.series')}
    aria-label={t('menus.of', { title: s.title })}
    aria-haspopup="menu"
    onclick={(e) => menu.open(e, { series: s })}><Ellipsis /></button
  >
</div>

<style>
  .resume {
    position: relative;
  }
  .poster {
    aspect-ratio: 16/9;
    --focus: 30%;
  }
  .poster :global(.thumb) {
    width: 100%;
    height: 100%;
    grid-template-rows: minmax(0, 1fr);
  }
  .info {
    width: calc(100% - 2.6rem);
    display: block;
    text-align: left;
  }
  .play {
    position: absolute;
    left: 0.85rem;
    bottom: 0.85rem;
    background: #111116ce;
    color: white;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border-radius: 50%;
  }
  .card:hover .play {
    background: var(--pink);
    color: #111116;
  }
  .icon {
    position: absolute;
    bottom: 0.32rem;
    right: 0;
  }
</style>
