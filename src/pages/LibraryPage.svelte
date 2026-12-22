<script lang="ts">
  import { File, FolderOpen, FolderPlus, LayoutGrid, Library, List, X } from '@lucide/svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { arrows } from '../commands/keys'
  import { basename, plural } from '../lib/format'
  import Hero from '../parts/Hero.svelte'
  import SeriesCard from '../parts/SeriesCard.svelte'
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
  {#if folder}<button class="demo" onclick={() => (router.within = 0)} title="Ver todas las carpetas">
      {basename(folder.path)}
      <X size={15} />
    </button>{/if}
  {#if !home && !router.compact}<select class="sort" aria-label="Ordenar por" bind:value={router.sort}>
      <option>Actividad reciente</option><option>Nombre</option>
    </select>{/if}
  <div class="layouts">
    <button
      class={['icon', { current: !router.listing }]}
      onclick={() => (router.listing = router.compact && !router.listing)}
      aria-pressed={!router.listing}
      aria-label="Cuadrícula"
    >
      <LayoutGrid fill={!router.listing ? 'currentColor' : 'none'} />
    </button>
    <button
      class={['icon', { current: router.listing }]}
      onclick={() => (router.listing = !router.compact || !router.listing)}
      aria-pressed={router.listing}
      aria-label="Lista"
    >
      <List />
    </button>
  </div>
  {#if !home}<button class="icon add" aria-label="Añadir carpeta" onclick={addFolder}>
      <FolderPlus />
    </button>{/if}
</div>
{#if list.length && router.listing}
  <SeriesTable {list} />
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
      <h2>Hay {plural(library.db.items.length, 'archivo')} por identificar</h2>
      <p>Elige a qué serie pertenecen para verlos aquí.</p>
      <button class="btn primary" onclick={() => router.go('Carpetas')}>Identificar archivos</button>
    {:else}<FolderOpen />
      <h2>Tu biblioteca está vacía</h2>
      <button class="btn primary" onclick={addFolder}>Añadir carpeta</button>{/if}
  </div>
{/if}
