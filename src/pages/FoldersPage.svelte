<script lang="ts">
  import {
    Folder,
    FolderPlus,
    FolderOpen,
    Library,
    RefreshCw,
    Trash2,
    CheckCircle2,
    TriangleAlert,
    File,
    Search,
    Server,
    FolderX,
    Ellipsis,
  } from '@lucide/svelte'
  import { addFolder, refresh, relocate } from '../commands/folders.svelte'
  import { identify, reveal } from '../commands/episodes'
  import { basename, dirname } from '../lib/format'
  import { t } from '../lib/i18n'
  import { byFolder, group } from '../lib/series'
  import Artwork from '../parts/Artwork.svelte'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'
  let db = $derived(library.db)
  let folders = $derived.by(() => {
    const items = byFolder(db.items)
    return db.folders.map((f) => {
      const list = group(items.get(f.id) ?? [])
      let available = 0
      for (const s of list) for (const m of s.items) if (!m.missing) available++
      return { f, list, available }
    })
  })
  let busy = $derived(!!notices.busy)
  let unsure = $derived(db.items.filter((m) => m.unsure && !m.missing))
  let total = $derived(library.series.length)
  let pendingTitle = $state<HTMLHeadingElement>()
  function showPending() {
    pendingTitle?.focus({ preventScroll: true })
    pendingTitle?.scrollIntoView({ block: 'start' })
  }
</script>

<div class="heading">
  <h1>{t('places.folders')}</h1>
  {#if db.folders.length || unsure.length}
    <button class="btn primary" onclick={addFolder}><FolderPlus />{t('common.addFolder')}</button>
  {/if}
</div>
{#if db.folders.length || unsure.length}
  <p class="summary metadata">
    <span>{t('counts.folders', { n: db.folders.length })}</span>
    <span>{t('counts.series', { n: total })}</span>
    {#if unsure.length}
      <button onclick={showPending}>{t('folders.unidentified', { n: unsure.length })}</button>
    {/if}
  </p>
{/if}
{#each folders as { f, list, available } (f.id)}
  <div class="row folder">
    <div class="covers">
      {#each [0, 1, 2] as i}<div>
          {#if list[i]}<Artwork item={list[i].current} />{:else if !f.online}<FolderX />{/if}
        </div>{/each}
    </div>
    <div class="grow">
      <h3>
        {#if f.path.startsWith('\\\\')}<Server />{:else}<Folder />{/if}<span>{basename(f.path)}</span>
      </h3>
      <p title={f.path}>{f.path}</p>
      <p class="inline-facts">
        <span>{t('counts.series', { n: list.length })}</span>
        <span>{t('counts.episodes', { n: available })}</span>
        {#if !f.deep}<span>{t('folders.shallow')}</span>{/if}
      </p>
    </div>
    <div class="state">
      <span class={['status', { offline: !f.online }]}>
        {#if f.online}<CheckCircle2 />{t('folders.available')}
        {:else}<TriangleAlert />{t('folders.offline')}{/if}
      </span>
      {#if !f.online}<small>{t('folders.kept')}</small>{/if}
    </div>
    {#if f.online}
      <button
        class="btn"
        onclick={() => {
          router.go('library')
          router.within = f.id
        }}
      >
        <Library />{t('folders.viewInLibrary')}
      </button>
      <button
        class="icon"
        disabled={busy}
        aria-label={t('folders.refresh')}
        title={t('folders.refresh')}
        onclick={() => refresh(f.id)}
      >
        <RefreshCw />
      </button>
      <button
        class="icon"
        aria-label={t('folders.explorer')}
        title={t('folders.explorer')}
        onclick={() => reveal(f.id, true)}
      >
        <FolderOpen />
      </button>
    {:else}
      <button class="btn" disabled={busy} onclick={() => refresh(f.id)}>
        <RefreshCw />{t('actions.retry')}
      </button>
      <button class="btn outline" disabled={busy} onclick={() => relocate(f.id)}>
        <FolderOpen />{t('folders.move')}
      </button>
    {/if}
    <button
      class="icon"
      aria-label={t('dialogs.forgetFolder.title')}
      title={t('dialogs.forgetFolder.title')}
      onclick={() => dialogs.show('forgetFolder', { folder: f })}
    >
      <Trash2 />
    </button>
  </div>
{/each}
{#if !db.folders.length && !unsure.length}
  <div class="empty">
    <FolderOpen />
    <h2>{t('folders.empty')}</h2>
    <p>{t('folders.choose')}</p>
    <button class="btn primary" onclick={addFolder}><FolderPlus />{t('common.addFolder')}</button>
  </div>
{/if}
{#if unsure.length}
  <h2 class="unsure-title" tabindex="-1" bind:this={pendingTitle}>{t('folders.toIdentify')}</h2>
  {#each unsure as m (m.id)}
    <div class="row unsure">
      <File />
      <div class="grow">
        <h3>{basename(m.path)}</h3>
        <p title={m.path}>{dirname(m.path).split(/[/\\]/).slice(-2).join(' / ')}</p>
      </div>
      <button class="btn outline" onclick={() => identify(m)}><Search />{t('actions.identify')}</button>
      <button
        class="icon"
        title={t('menus.file')}
        aria-label={t('menus.of', { title: basename(m.path) })}
        aria-haspopup="menu"
        onclick={(e) => menu.open(e, { m })}
      >
        <Ellipsis />
      </button>
    </div>
  {/each}
{/if}
