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
  import { basename, dirname, plural } from '../lib/format'
  import { group } from '../lib/series'
  import Artwork from '../parts/Artwork.svelte'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'
  let db = $derived(library.db)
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
  <h1>Carpetas</h1>
  {#if db.folders.length || unsure.length}
    <button class="btn primary" onclick={addFolder}><FolderPlus />Añadir carpeta</button>
  {/if}
</div>
{#if db.folders.length || unsure.length}
  <p class="summary">
    {plural(db.folders.length, 'carpeta')} · {plural(total, 'serie')}
    {#if unsure.length}
      · <button onclick={showPending}>{plural(unsure.length, 'archivo')} por identificar</button>
    {/if}
  </p>
{/if}
{#each db.folders as f (f.id)}
  {const list = $derived(group(db.items.filter((m) => m.folder === f.id)))}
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
      <p>
        {plural(list.length, 'serie')} · {plural(
          list.reduce((n, s) => n + s.items.filter((m) => !m.missing).length, 0),
          'episodio',
        )}{f.deep ? '' : ' · Sin subcarpetas'}
      </p>
    </div>
    <div class="state">
      <span class={['status', { offline: !f.online }]}>
        {#if f.online}<CheckCircle2 />Disponible{:else}<TriangleAlert />Sin conexión{/if}
      </span>
      {#if !f.online}<small>Tu progreso sigue guardado.</small>{/if}
    </div>
    {#if f.online}
      <button
        class="btn"
        onclick={() => {
          router.go('Biblioteca')
          router.within = f.id
        }}
      >
        <Library />Ver en biblioteca
      </button>
      <button
        class="icon"
        disabled={busy}
        aria-label="Actualizar"
        title="Actualizar"
        onclick={() => refresh(f.id)}
      >
        <RefreshCw />
      </button>
      <button
        class="icon"
        aria-label="Abrir en el Explorador"
        title="Abrir en el Explorador"
        onclick={() => reveal(f.id, true)}
      >
        <FolderOpen />
      </button>
    {:else}
      <button class="btn" disabled={busy} onclick={() => refresh(f.id)}>
        <RefreshCw />Reintentar
      </button>
      <button class="btn outline" disabled={busy} onclick={() => relocate(f.id)}>
        <FolderOpen />Cambiar ubicación
      </button>
    {/if}
    <button
      class="icon"
      aria-label="Quitar carpeta"
      title="Quitar carpeta"
      onclick={() => dialogs.show('Quitar carpeta', { folder: f })}
    >
      <Trash2 />
    </button>
  </div>
{/each}
{#if !db.folders.length && !unsure.length}
  <div class="empty">
    <FolderOpen />
    <h2>¿Dónde guardas tus series?</h2>
    <p>Elige una carpeta de tu equipo o de la red.</p>
    <button class="btn primary" onclick={addFolder}><FolderPlus />Añadir carpeta</button>
  </div>
{/if}
{#if unsure.length}
  <h2 class="unsure-title" tabindex="-1" bind:this={pendingTitle}>Por identificar</h2>
  {#each unsure as m (m.id)}
    <div class="row unsure">
      <File />
      <div class="grow">
        <h3>{basename(m.path)}</h3>
        <p title={m.path}>{dirname(m.path).split(/[/\\]/).slice(-2).join(' / ')}</p>
      </div>
      <button class="btn outline" onclick={() => identify(m)}><Search />Identificar</button>
      <button
        class="icon"
        title="Opciones del archivo"
        aria-label={'Opciones de ' + basename(m.path)}
        aria-haspopup="menu"
        onclick={(e) => menu.open(e, { m })}
      >
        <Ellipsis />
      </button>
    </div>
  {/each}
{/if}
