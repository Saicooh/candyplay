<script lang="ts">
  import { Ellipsis, FolderX } from '@lucide/svelte'
  import { menu } from '../state/dialogs.svelte'
  import { description, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  let { s, plain = false }: { s: Series; plain?: boolean } = $props()
  let m = $derived(s.current)
</script>

<div class="tile">
  <button
    class="card"
    data-series={s.title}
    onclick={() => router.open(s)}
    oncontextmenu={(e) => menu.open(e, { series: s })}
  >
    <div class="poster">
      <Artwork item={m} />
      {#if !plain}
        {#if library.offline(m)}<span class="badge"><FolderX size={15} />{t('episode.offline')}</span
          >{/if}
        {#if m.position && !m.watched}<div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
      {/if}
    </div>
    <div class="info">
      <h3 title={s.title}>{s.title}</h3>
      <p class="progress-note">
        {#each description(s) as part}<span>{part}</span>{/each}
      </p>
    </div>
  </button>
  {#if !plain}
    <button
      class="card-menu icon"
      title={t('menus.series')}
      aria-label={t('menus.of', { title: s.title })}
      aria-haspopup="menu"
      onclick={(e) => menu.open(e, { series: s })}><Ellipsis /></button
    >
  {/if}
</div>

<style>
  .tile {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
  }
  .tile > button {
    grid-area: 1 / 1;
  }
  .card-menu {
    place-self: start end;
    z-index: 1;
    margin: 0.5rem;
    background: #101016dc;
    color: white;
  }
  @media (hover: hover) {
    .tile:not(:hover, :focus-within) .card-menu {
      opacity: 0;
    }
  }
</style>
