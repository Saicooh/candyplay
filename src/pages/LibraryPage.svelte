<script lang="ts">
  import { File, FolderOpen, FolderPlus, LayoutGrid, Library, List, X } from '@lucide/svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { arrows } from '../commands/keys'
  import { basename, plural } from '../lib/format'
  import Hero from '../parts/Hero.svelte'
  import SeriesCard from '../parts/SeriesCard.svelte'
  import CollectionRow from '../parts/CollectionRow.svelte'
  import SeriesTable from '../parts/SeriesTable.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  let home = $derived(router.page === 'Inicio')
  let filters = $derived(home ? ['En curso', 'Todas'] : library.filters)
  // Una serie en pausa no invita a continuarla.
  let first = $derived(library.series.find((s) => s.status !== 'Pausadas') ?? library.series[0])
  let folder = $derived(home ? undefined : library.db.folders.find((f) => f.id === router.within))
  let list = $derived.by(() => {
    const found = library.series.filter(
      (s) =>
        (router.tab === 'Todas' || s.status === router.tab) &&
        (!folder || s.items.some((m) => m.folder === folder.id)),
    )
    return router.sort === 'Nombre' && !home
      ? found.sort((a, b) => a.title.localeCompare(b.title, 'es', { numeric: true }))
      : found
  })
</script>

{#if home && first}<Hero s={first} />{/if}
<div class={['heading', { home }]}>
  <h1>Mi biblioteca</h1>
  {#if library.series.length}
    {#if router.compact}<select class="filter" aria-label="Mostrar" bind:value={router.tab}>
        {#each filters as t}<option>{t}</option>{/each}
      </select>
    {:else}
      <div class="tabs">
        {#each filters as t}<button
            class={[{ active: router.tab === t }]}
            aria-current={router.tab === t ? 'true' : undefined}
            onclick={() => (router.tab = t)}
          >
            {t}
          </button>{/each}
      </div>
    {/if}
    {#if !home}<select class="sort" aria-label="Ordenar por" bind:value={router.sort}>
        <option>Actividad reciente</option><option>Nombre</option>
      </select>{/if}
    <div class="layouts">
      <button
        class={['icon', { current: !router.listing }]}
        onclick={() => (router.listing = false)}
        title="Cuadrícula"
        aria-pressed={!router.listing}
        aria-label="Cuadrícula"
      >
        <LayoutGrid fill={!router.listing ? 'currentColor' : 'none'} />
      </button>
      <button
        class={['icon', { current: router.listing }]}
        onclick={() => (router.listing = true)}
        title="Lista"
        aria-pressed={router.listing}
        aria-label="Lista"
      >
        <List />
      </button>
    </div>
    {#if !home}<button
        class="icon add"
        aria-label="Añadir carpeta"
        title="Añadir carpeta"
        onclick={addFolder}
      >
        <FolderPlus />
      </button>{/if}
  {/if}
</div>
{#if folder}
  <button
    class="demo folder-filter"
    onclick={() => (router.within = 0)}
    title={folder.path}
    aria-label={'Quitar filtro de carpeta ' + folder.path}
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
    {#if library.series.length}<Library />
      <h2>No hay series en esta sección</h2>
      <button
        class="btn"
        onclick={() => {
          router.tab = 'Todas'
          router.within = 0
        }}
      >
        Ver todas
      </button>
    {:else if library.db.items.length}<File />
      <h2>{plural(library.db.items.length, 'archivo')} por identificar</h2>
      <button class="btn primary" onclick={() => router.go('Carpetas')}>Ir a Carpetas</button>
    {:else}<FolderOpen />
      <h2>Añade tu primera serie</h2>
      <button class="btn primary" onclick={addFolder}><FolderPlus />Añadir carpeta</button>{/if}
  </div>
{/if}

<style>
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
