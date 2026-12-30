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
    ListChecks,
  } from '@lucide/svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import { addFolder, refresh, relocate } from '../commands/folders.svelte'
  import { identify, identifyMany, reveal } from '../commands/episodes'
  import { basename, dirname } from '../lib/format'
  import { t } from '../lib/i18n'
  import { byName } from '../lib/placing'
  import { byFolder, group } from '../lib/series'
  import type { Media } from '../lib/types'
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
  let places = $derived.by(() => {
    const found = new Map<string, Media[]>()
    for (const m of unsure) {
      const path = dirname(m.path)
      const list = found.get(path)
      if (list) list.push(m)
      else found.set(path, [m])
    }
    return [...found].map(([path, files]) => ({ path, files: byName(files) }))
  })
  const chosen = new SvelteSet<number>()
  let picked = $derived(unsure.filter((m) => chosen.has(m.id)))
  function choose(files: Media[], on: boolean) {
    for (const m of files) {
      if (on) chosen.add(m.id)
      else chosen.delete(m.id)
    }
  }
  const short = (path: string) => path.split(/[/\\]/).slice(-2).join(' / ')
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
      {#if !library.sample}
        <label class="auto-watch">
          <input
            type="checkbox"
            checked={f.watching}
            disabled={busy}
            onchange={(e) => {
              const input = e.currentTarget
              const enabled = input.checked
              input.checked = !!f.watching
              void library.run(t('notices.saving'), 'watch_folder', { id: f.id, enabled })
            }}
          />
          {t('one.watch')}
        </label>
      {/if}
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
  <div class="unsure-title">
    <h2 tabindex="-1" bind:this={pendingTitle}>{t('folders.toIdentify')}</h2>
    {#if picked.length > 1}
      <button class="btn primary" onclick={() => identifyMany(picked)}>
        <ListChecks />{t('folders.together', { n: picked.length })}
      </button>
    {:else if unsure.length > 1}<p>{t('folders.select')}</p>{/if}
  </div>
  {#each places as { path, files } (path)}
    {#if files.length > 1}
      <label class="place">
        <input
          type="checkbox"
          class="tick"
          checked={files.every((m) => chosen.has(m.id))}
          onchange={(e) => choose(files, e.currentTarget.checked)}
        />
        <b title={path}>{short(path)}</b>
        <small>{t('counts.videos', { n: files.length })}</small>
      </label>
    {/if}
    {#each files as m (m.id)}
      <div class="row unsure">
        {#if unsure.length > 1}
          <input
            type="checkbox"
            class="tick"
            aria-label={t('folders.pick', { file: basename(m.path) })}
            checked={chosen.has(m.id)}
            onchange={(e) => choose([m], e.currentTarget.checked)}
          />
        {/if}
        <File />
        <div class="grow">
          <h3>{basename(m.path)}</h3>
          <p title={m.path}>{short(path)}</p>
        </div>
        <button class="btn outline" onclick={() => identify(m)}><Search />{t('actions.identify')}</button
        >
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
  {/each}
{/if}

<style>
  .auto-watch {
    margin: 0.5rem 0 0;
    font-size: 0.95rem;
    justify-content: start;
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    cursor: pointer;
  }
  .auto-watch input {
    accent-color: var(--accent);
  }
  .place {
    justify-content: start;
    margin: 0;
    padding: 0 2.2rem;
  }
  .row + .place {
    margin-top: 1rem;
  }
  .place small {
    margin: 0;
  }
</style>
