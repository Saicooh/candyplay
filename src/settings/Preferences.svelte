<script lang="ts">
  import {
    Check,
    RotateCcw,
    Palette,
    Library,
    CirclePlay,
    MonitorPlay,
    Captions,
    Plug,
    Keyboard,
    Info,
  } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { clone, defaults, sections, type Section } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import About from './About.svelte'
  import Integrations from './Integrations.svelte'
  import Picture from './Picture.svelte'
  import Appearance from './Appearance.svelte'
  import LibrarySettings from './LibrarySettings.svelte'
  import Controls from './Controls.svelte'
  import Playback from './Playback.svelte'
  import Shortcuts from './Shortcuts.svelte'
  import Skins from './Skins.svelte'
  import Subtitles from './Subtitles.svelte'
  const icons = {
    appearance: Palette,
    library: Library,
    playback: CirclePlay,
    picture: MonitorPlay,
    subtitles: Captions,
    integrations: Plug,
    shortcuts: Keyboard,
    about: Info,
  }
  const pages = (Object.keys(sections) as Section[]).map((page) => ({ page, Icon: icons[page] }))
  function select(section: Section) {
    router.settingsTab = section
    openSection('')
  }

  let sub = $state<'' | 'skins' | 'controls'>('')
  let editing = $state('')
  let tab = $derived(router.settingsTab)
  let confirmed = $state(false)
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
    if (tab === 'library') preferences.tokenDraft = undefined
    editing = ''
  }
  async function save() {
    confirmed = await preferences.save()
  }
</script>

{#if sub === 'skins'}
  <Skins onclose={() => openSection('')} />
{:else}
  <div class="preferences">
    <div class="settings-index">
      <h1>{t('places.settings')}</h1>
      <div class="categories" role="group" aria-label={t('places.settings')}>
        {#each pages as { page, Icon }}
          <button
            class={{ selected: page === tab }}
            aria-current={page === tab ? 'page' : undefined}
            onclick={() => select(page)}
          >
            <Icon />{t(`settings.sections.${page}`)}
          </button>
        {/each}
      </div>
      <select
        aria-label={t('places.settings')}
        value={tab}
        onchange={(event) => select(event.currentTarget.value as Section)}
      >
        {#each pages as { page }}<option value={page}>{t(`settings.sections.${page}`)}</option>{/each}
      </select>
    </div>
    <div class="settings-body">
      {#if sub === 'controls'}
        <Controls onclose={() => openSection('')} />
      {:else}
        <h1>{t(`settings.sections.${tab}`)}</h1>
        {#if tab === 'appearance'}
          <Appearance onskins={() => openSection('skins')} oncontrols={() => openSection('controls')} />
        {:else if tab === 'library'}
          <LibrarySettings />
        {:else if tab === 'playback'}
          <Playback />
        {:else if tab === 'picture'}
          <Picture />
        {:else if tab === 'subtitles'}
          <Subtitles />
        {:else if tab === 'integrations'}
          <Integrations />
        {:else if tab === 'about'}
          <About />
        {:else}
          <Shortcuts bind:editing />
        {/if}
      {/if}
    </div>
  </div>
  <div class="settings-foot">
    <button onclick={reset} title={t('settings.footer.resetNote')}
      ><RotateCcw />{t(sub ? 'settings.footer.resetControls' : 'settings.footer.resetSection')}</button
    >
    <div class="actions">
      <button class="btn plain" onclick={() => router.go('home')}>
        {t(preferences.dirty ? 'common.cancel' : 'settings.footer.done')}
      </button>
      <button
        class={['btn primary save', { confirmed }]}
        aria-live="polite"
        disabled={!preferences.dirty || preferences.saving}
        onclick={save}
      >
        {#if confirmed}<Check size={18} />{t('settings.footer.saved')}{:else}{t(
            preferences.saving ? 'settings.footer.saving' : 'settings.footer.save',
          )}{/if}
      </button>
    </div>
  </div>
{/if}
