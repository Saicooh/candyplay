<script lang="ts">
  import { Check, Monitor, Moon, Settings2, Sun } from '@lucide/svelte'
  import { languages } from '../language'
  import { t } from '../lib/i18n'
  import { accents, skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { oncontrols }: { oncontrols: () => void } = $props()
  const modes = [
    { v: 'light', icon: Sun, t: t('settings.appearance.light') },
    { v: 'dark', icon: Moon, t: t('settings.appearance.dark') },
    { v: 'system', icon: Monitor, t: t('settings.appearance.system') },
  ]
  const accentNames = [
    t('settings.colors.pink'),
    t('settings.colors.violet'),
    t('settings.colors.blue'),
    t('settings.colors.turquoise'),
    t('settings.colors.orange'),
  ]
  const sizes = [t('settings.sizes.small'), t('settings.sizes.medium'), t('settings.sizes.large')]
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
  function choose(id: string) {
    prefs.skin = id
    prefs.skinAuto = false
  }
</script>

<div class="settings-layout">
  <section>
    <label>
      <span>
        {t('settings.appearance.language')}
        {#if prefs.language !== preferences.saved.language}
          <small>{t('settings.appearance.languageNote')}</small>
        {/if}
      </span>
      <select bind:value={prefs.language}>
        <option value="auto">{t('languages.auto')}</option>
        {#each languages as [id, name]}<option value={id}>{name}</option>{/each}
      </select>
    </label>
    <hr />
    <h2>{t('settings.appearance.theme')}</h2>
    <div class="modes">
      {#each modes as m}
        <button
          class={['btn outline', { primary: prefs.theme === m.v }]}
          aria-pressed={prefs.theme === m.v}
          onclick={() => (prefs.theme = m.v)}
        >
          <m.icon size={18} />{m.t}
        </button>
      {/each}
    </div>
    <hr />
    <div class="field">
      {t('settings.appearance.accent')}
      <div class="colors">
        {#each accents as a, i}<button
            class={[{ chosen: a === prefs.accent }]}
            style:background={a}
            aria-label={accentNames[i]}
            aria-pressed={a === prefs.accent}
            onclick={() => (prefs.accent = a)}
          >
            {#if a === prefs.accent}<Check size={16} />{/if}
          </button>{/each}
      </div>
    </div>
    <label>
      {t('settings.appearance.controlSize')}<select bind:value={prefs.size}>
        {#each [85, 100, 115] as s, i}<option value={s}>{sizes[i]}</option>{/each}
      </select>
    </label>
    <label>
      {t('settings.appearance.hideAfter')}<select bind:value={prefs.hide}>
        {#each [1, 2, 3, 5, 8] as n}<option value={n}>{t('settings.seconds', { n })}</option>{/each}
      </select>
    </label>
  </section>
  <section>
    <div class="field preview-title">
      <h2>{t('settings.preview.title')}</h2>
      <button class="btn" onclick={oncontrols}>
        <Settings2 />{t('settings.appearance.customize')}
      </button>
    </div>
    <PlayerPreview {prefs} {skin} />
    <div class="field skins-title">
      <h2>{t('settings.appearance.playerStyle')}</h2>
      <label>
        {t('settings.appearance.sameTheme')}<input
          type="checkbox"
          role="switch"
          bind:checked={prefs.skinAuto}
        />
      </label>
    </div>
    <div class="skins" role="group" aria-label={t('settings.appearance.playerStyle')}>
      {#each Object.entries(skins) as [id, name]}
        <button class={{ chosen: id === skin }} aria-pressed={id === skin} onclick={() => choose(id)}>
          <PlayerPreview {prefs} skin={id} mini />{name}
        </button>
      {/each}
    </div>
  </section>
</div>
