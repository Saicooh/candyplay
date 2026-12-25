<script lang="ts">
  import { Check, RotateCcw } from '@lucide/svelte'
  import { clone, defaults, sections } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Appearance from './Appearance.svelte'
  import LibrarySettings from './LibrarySettings.svelte'
  import Controls from './Controls.svelte'
  import Playback from './Playback.svelte'
  import Shortcuts from './Shortcuts.svelte'
  import Skins from './Skins.svelte'
  import Subtitles from './Subtitles.svelte'
  let sub = $state<'' | 'skins' | 'controls'>('')
  let editing = $state('')
  let tab = $derived(router.settingsTab)
  let confirmed = $state(false)
  // Si el desplegable queda junto al pie fijo, muestra también su contenido.
  $effect(() => {
    const main = router.body
    function showDetails(event: Event) {
      const fold = event.target
      if (
        fold instanceof HTMLDetailsElement &&
        fold.open &&
        fold.matches('.settings-layout :is(.fold, .tuning details)')
      ) {
        fold.scrollIntoView({ block: 'nearest' })
      }
    }
    main.addEventListener('toggle', showDetails, true)
    return () => main.removeEventListener('toggle', showDetails, true)
  })
  $effect(() => {
    if (!confirmed) return
    if (preferences.dirty) {
      confirmed = false
      return
    }
    const timeout = setTimeout(() => (confirmed = false), 2300)
    return () => clearTimeout(timeout)
  })
  function openSection(section: typeof sub) {
    sub = section
    confirmed = false
    editing = ''
    router.body.scrollTop = 0
  }
  function reset() {
    const fresh = clone(defaults)
    const names = sub === 'controls' ? (['controls'] as const) : sections[tab]
    Object.assign(preferences.draft!, Object.fromEntries(names.map((k) => [k, fresh[k]])))
    if (tab === 'Biblioteca') preferences.tokenDraft = undefined
    editing = ''
  }
  async function save() {
    confirmed = await preferences.save()
  }
</script>

{#if sub === 'skins'}
  <Skins onclose={() => openSection('')} />
{:else}
  <h1>Ajustes</h1>
  <div class="tabs prefs-tabs">
    {#each Object.keys(sections) as p}
      <button
        class={[{ active: p === tab }]}
        aria-current={p === tab ? 'page' : undefined}
        onclick={() => {
          router.settingsTab = p
          openSection('')
        }}
      >
        {p}
      </button>
    {/each}
  </div>
  {#if sub === 'controls'}
    <Controls onclose={() => openSection('')} />
  {:else if tab === 'Apariencia'}
    <Appearance onskins={() => openSection('skins')} oncontrols={() => openSection('controls')} />
  {:else if tab === 'Biblioteca'}
    <LibrarySettings />
  {:else if tab === 'Reproducción'}
    <Playback />
  {:else if tab === 'Subtítulos'}
    <Subtitles />
  {:else}
    <Shortcuts bind:editing />
  {/if}
  <div class="settings-foot">
    <button onclick={reset} title="Restaura solo los ajustes de esta sección"
      ><RotateCcw />Restablecer {sub ? 'controles' : 'esta sección'}</button
    >
    <div class="actions">
      <button class="btn plain" onclick={() => router.go('Inicio')}>
        {preferences.dirty ? 'Cancelar' : 'Listo'}
      </button>
      <button
        class={['btn primary save', { confirmed }]}
        aria-live="polite"
        disabled={!preferences.dirty || preferences.saving}
        onclick={save}
      >
        {#if confirmed}<Check size={18} />Guardado{:else}{preferences.saving
            ? 'Guardando…'
            : 'Guardar cambios'}{/if}
      </button>
    </div>
  </div>
{/if}
