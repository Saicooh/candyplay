<script lang="ts">
  import { FolderOpen, ListVideo, Menu, Minus, Search, Square, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { plural } from '../lib/format'
  import { keyCaps } from '../lib/shortcuts'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { win } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { queue } from '../state/queue.svelte'
  import { router } from '../state/router.svelte'
  let welcome = $derived(router.page === 'Inicio' && !library.db.items.length)
  async function toggleDrawer() {
    router.drawer = !router.drawer
    await tick()
    if (router.drawer) document.querySelector<HTMLElement>('nav .active')?.focus()
  }
  function searchKeys(e: KeyboardEvent) {
    if (e.isComposing) return
    const first = (selector: string) => router.body.querySelector<HTMLElement>(selector)
    if (e.key === 'Enter' && router.page === 'Resultados') {
      // El foco se mueve al abrir la serie. Evita que Intro active también «Volver».
      e.preventDefault()
      first('.results button')?.click()
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      first('.results button, [data-series]')?.focus()
    }
  }
</script>

<header data-tauri-drag-region>
  {#if router.compact}<button
      class="icon burger"
      aria-label="Menú"
      aria-expanded={router.drawer}
      onclick={toggleDrawer}
    >
      <Menu />
    </button>{/if}
  <button class="brand" aria-label="Candyplay · Inicio" onclick={() => router.go('Inicio')}>
    <img src="/candy.svg" alt="" /><span>candyplay</span>
  </button>
  {#if library.sample}<button class="demo" onclick={toggleExample} title="Salir del ejemplo">
      Ejemplo <X size={15} />
    </button>{/if}
  <div class="search">
    <Search size={19} /><input
      aria-label="Buscar en mi biblioteca"
      placeholder="Buscar en mi biblioteca"
      bind:this={router.searchbox}
      value={router.query}
      onfocus={() => (router.drawer = false)}
      oninput={(event) => router.search(event.currentTarget.value)}
      onkeydown={searchKeys}
    />
    {#if router.query}<button
        aria-label="Borrar búsqueda"
        onclick={() => {
          router.clearSearch()
          router.searchbox.focus()
        }}
      >
        <X />
      </button>{:else if preferences.saved.keys.search}<kbd
        >{keyCaps(preferences.saved.keys.search).join(' + ')}</kbd
      >{/if}
  </div>
  {#if queue.items.length}<button
      class="queue"
      title="Cola de reproducción"
      aria-label={'Cola: ' + plural(queue.items.length, 'episodio')}
      onclick={() => dialogs.show('Cola de reproducción')}
    >
      <ListVideo /><span>Cola</span><b>{queue.items.length}</b>
    </button>{/if}
  {#if !welcome}<button
      class="open"
      onclick={chooseFile}
      title="Abrir archivo"
      aria-label="Abrir archivo"
    >
      <FolderOpen /><span>Abrir archivo</span>
    </button>{/if}
  {#if win}<div class="window">
      <button aria-label="Minimizar" onclick={() => win?.minimize()}><Minus /></button><button
        aria-label="Maximizar"
        onclick={() => win?.toggleMaximize()}
      >
        <Square size={14} />
      </button><button
        aria-label="Cerrar"
        onclick={() => (preferences.dirty ? router.ask(() => win?.close()) : win?.close())}
      >
        <X />
      </button>
    </div>{/if}
</header>
