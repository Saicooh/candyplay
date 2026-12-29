<script lang="ts">
  import { Ellipsis, FolderX, Play, RefreshCw, FolderSearch } from '@lucide/svelte'
  import { arrows } from '../commands/keys'
  import { playOrLocate } from '../commands/playback.svelte'
  import { dayName, hour, progress, remaining, tag } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  let { list }: { list: Series[] } = $props()
  const note = (s: Series) =>
    s.status === 'watching' ? t('library.nextEpisode') : t(`status.${s.status}`)
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="table" onkeydown={arrows}>
  <div class="table-head">
    <span>{t('fields.series')}</span><span>{t('fields.episode')}</span>
    <span>{t('library.progress')}</span><span>{t('library.lastPlayed')}</span>
  </div>
  {#each list as s (s.title)}
    {const m = $derived(s.current)}
    {const started = $derived(m.position > 0 && !m.watched && s.status !== 'paused')}
    {const action = $derived(library.offline(m) ? 'retry' : m.missing ? 'locate' : started ? 'resume' : 'play')}
    <div class="table-row">
      <button
        data-series={s.title}
        onclick={() => router.open(s)}
        oncontextmenu={(e) => menu.open(e, { series: s })}
      >
        <div class="poster"><Artwork item={m} /></div>
        <h3>{s.title}</h3>
      </button>
      <b>{tag(m)}</b>
      <div>
        {#if library.offline(m)}<span class="status offline"><FolderX />{t('episode.offline')}</span>
        {:else if m.missing && s.status !== 'finished' && s.status !== 'paused'}<span
            class="status offline"><FolderSearch />{t('episode.missing')}</span
          >
        {:else if started}<div class="bar"><i style:width={progress(m) + '%'}></i></div>
          <small>{remaining(m)}</small>
        {:else}<small>{note(s)}</small>{/if}
      </div>
      <small>{s.played ? dayName(s.played) + ', ' + hour(s.played) : t('library.neverPlayed')}</small>
      <button
        class="icon"
        data-media={m.id}
        title={t(`actions.${action}`)}
        aria-label={t(`library.action.${action}`, { title: s.title })}
        onclick={() => playOrLocate(m)}
      >
        {#if library.offline(m)}<RefreshCw />
        {:else if m.missing}<FolderSearch />
        {:else}<Play fill="currentColor" size={18} />{/if}
      </button>
      <button
        class="icon"
        title={t('menus.episode')}
        aria-label={t('menus.of', { title: s.title })}
        aria-haspopup="menu"
        onclick={(e) => menu.open(e, { m })}
      >
        <Ellipsis />
      </button>
    </div>
  {/each}
</div>
