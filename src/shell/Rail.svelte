<script lang="ts">
  import { Folder, History, House, Library, Settings } from '@lucide/svelte'
  import { router } from '../state/router.svelte'
  const places = [
    { name: 'Inicio', icon: House },
    { name: 'Biblioteca', icon: Library },
    { name: 'Carpetas', icon: Folder },
    { name: 'Historial', icon: History },
    { name: 'Ajustes', icon: Settings },
  ] as const
  let here = $derived(
    router.page === 'Identificar'
      ? 'Carpetas'
      : router.page === 'Serie' || router.page === 'Resultados'
        ? 'Biblioteca'
        : router.view,
  )
</script>

<nav>
  {#each places as { name, icon: Icon }}
    <button
      class={[{ active: here === name }]}
      aria-current={here === name ? 'page' : undefined}
      onclick={() => router.go(name)}
    >
      <Icon fill={name === 'Inicio' && here === name ? 'currentColor' : 'none'} />{name}
    </button>
  {/each}
</nav>
