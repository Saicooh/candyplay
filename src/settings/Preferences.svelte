<script lang="ts">
  import { RotateCcw } from '@lucide/svelte'
  import { clone, defaults, sections } from '../lib/settings'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Appearance from './Appearance.svelte'
  import Controls from './Controls.svelte'
  import Playback from './Playback.svelte'
  import Shortcuts from './Shortcuts.svelte'
  import Skins from './Skins.svelte'
  import Subtitles from './Subtitles.svelte'
  let sub = $state<'' | 'skins' | 'controls'>('')
  let editing = $state('')
  let tab = $derived(router.settingsTab)
  function reset() {
    const fresh = clone(defaults)
    const names = sub === 'controls' ? (['controls'] as const) : sections[tab]
    Object.assign(preferences.draft!, Object.fromEntries(names.map((k) => [k, fresh[k]])))
    editing = ''
  }
  function save() {
    preferences.save()
    notices.show('Cambios guardados')
  }
</script>

{#if sub === 'skins'}
  <Skins onclose={() => (sub = '')} />
{:else}
  <h1>Ajustes</h1>
  <div class="tabs prefs-tabs">
    {#each Object.keys(sections) as p}
      <button
        class={[{ active: p === tab }]}
        aria-current={p === tab ? 'page' : undefined}
        onclick={() => {
          router.settingsTab = p
          sub = ''
          editing = ''
        }}
      >
        {p}
      </button>
    {/each}
  </div>
  {#if sub === 'controls'}
    <Controls onclose={() => (sub = '')} />
  {:else if tab === 'Apariencia'}
    <Appearance onskins={() => (sub = 'skins')} oncontrols={() => (sub = 'controls')} />
  {:else if tab === 'Reproducción'}
    <Playback />
  {:else if tab === 'Subtítulos'}
    <Subtitles />
  {:else}
    <Shortcuts bind:editing />
  {/if}
  <div class="settings-foot">
    <button onclick={reset}><RotateCcw />Restablecer {sub ? 'controles' : tab.toLowerCase()}</button>
    <div class="actions">
      <button class="btn plain" onclick={() => router.go('Inicio')}>Cancelar</button>
      <button class="btn primary" disabled={!preferences.dirty} onclick={save}>Guardar cambios</button>
    </div>
  </div>
{/if}
