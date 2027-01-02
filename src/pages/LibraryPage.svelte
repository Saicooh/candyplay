<script lang="ts">
  import {
    LibraryBig,
    Disc3,
    FileQuestion,
    Dices,
    File,
    FolderOpen,
    FolderPlus,
    Library,
    X,
  } from '@lucide/svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { arrows } from '../commands/keys'
  import { basename } from '../lib/format'
  import { locale, t } from '../lib/i18n'
  import { sortByName } from '../lib/titles'
  import SeriesCard from '../parts/SeriesCard.svelte'
  import CollectionRow from '../parts/CollectionRow.svelte'
  import Layouts from '../parts/Layouts.svelte'
  import SeriesTable from '../parts/SeriesTable.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  let filters = $derived(
    library.hidden.length ? [...library.filters, 'hidden' as const] : library.filters,
  )
  let folder = $derived(library.db.folders.find((f) => f.id === router.within))
  let list = $derived.by(() => {
    const hidden = router.tab === 'hidden'
    const found = (hidden ? library.hidden : library.visible).filter(
      (s) =>
        (hidden || router.tab === 'all' || s.status === router.tab) &&
        (!folder || s.items.some((m) => m.folder === folder.id)),
    )
    return router.sort === 'name' ? sortByName(found, locale) : found
  })
</script>

<div class="heading">
  <h1>{t('places.mine')}</h1>
  {#if library.series.length}
    {#if router.compact}<select class="filter" aria-label={t('library.show')} bind:value={router.tab}>
        {#each filters as f}<option value={f}>{t(`filters.${f}`)}</option>{/each}
      </select>
    {:else}
      <div class="tabs">
        {#each filters as f}<button
            class={[{ active: router.tab === f }]}
            aria-current={router.tab === f ? 'true' : undefined}
            onclick={() => (router.tab = f)}
          >
            {t(`filters.${f}`)}
          </button>{/each}
      </div>
    {/if}
    <select class="sort" aria-label={t('library.sort')} bind:value={router.sort}>
      <option value="recent">{t('library.recent')}</option>
      <option value="name">{t('library.name')}</option>
    </select>
    <button
      class="icon"
      aria-label={t('dialogs.roulette.title')}
      title={t('dialogs.roulette.title')}
      onclick={() => dialogs.show('roulette')}><Dices /></button
    >
    <Layouts listing={router.listing} choose={(listing) => (router.listing = listing)} />
    <button
      class="icon add"
      aria-label={t('common.addFolder')}
      title={t('common.addFolder')}
      onclick={addFolder}
    >
      <FolderPlus />
    </button>
  {/if}
</div>
{#if library.series.length}
  <div class="tools">
    <button class="btn plain" onclick={() => dialogs.show('shelves')}
      ><LibraryBig />{t('dialogs.shelves.title')}</button
    >
    <button class="btn plain" onclick={() => dialogs.show('gaps')}
      ><FileQuestion />{t('one.gaps')}</button
    >
    <button class="btn plain" onclick={() => dialogs.show('extras')}
      ><Disc3 />{t('dialogs.extras.title')}</button
    >
  </div>
{/if}
{#if folder}
  <button
    class="demo folder-filter"
    onclick={() => (router.within = 0)}
    title={folder.path}
    aria-label={t('library.clearFolder', { path: folder.path })}
  >
    <FolderOpen size={16} /><span>{basename(folder.path)}</span><X size={15} />
  </button>
{/if}
{#if list.length && router.listing}
  <SeriesTable {list} />
{:else if list.length && list.length <= 2 && !library.sample}
  <div class="collection-list">
    {#each list as s (s.title)}<CollectionRow {s} solo={list.length === 1} />{/each}
  </div>
{:else if list.length}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="shelf" onkeydown={arrows}>
    {#each list as s (s.title)}<SeriesCard {s} />{/each}
  </div>
{:else}
  <div class="empty">
    {#if library.hidden.length && !library.visible.length && router.tab !== 'hidden'}
      <Library />
      <h2>{t('library.allHidden')}</h2>
      <button
        class="btn"
        onclick={() => {
          router.go('library')
          router.tab = 'hidden'
        }}>{t('filters.hidden')}</button
      >
    {:else if library.series.length}<Library />
      <h2>{t('library.noneHere')}</h2>
      <button
        class="btn"
        onclick={() => {
          router.tab = 'all'
          router.within = 0
        }}
      >
        {t('library.viewAll')}
      </button>
    {:else if library.db.items.length}<File />
      <h2>{t('folders.unidentified', { n: library.db.items.length })}</h2>
      <button class="btn primary" onclick={() => router.go('folders')}>{t('library.toFolders')}</button>
    {:else}<FolderOpen />
      <h2>{t('library.empty')}</h2>
      <button class="btn primary" onclick={addFolder}><FolderPlus />{t('common.addFolder')}</button>{/if}
  </div>
{/if}

<style>
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 0.25rem 0 1rem;
  }
  .heading {
    flex-wrap: wrap;
  }
  .folder-filter {
    max-width: 100%;
    margin-bottom: 1rem;
  }
  .folder-filter span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .collection-list {
    display: grid;
    gap: 2rem 2.8rem;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 32rem), 1fr));
  }
</style>
