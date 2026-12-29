<script lang="ts">
  import { t } from '../lib/i18n'
  import { preferred } from '../lib/tracks'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  import Segments from './Segments.svelte'
  import Swatches from './Swatches.svelte'
  import Toggle from './Toggle.svelte'
  const colors = {
    '#ffffff': t('settings.colors.white'),
    '#ffe45c': t('settings.colors.yellow'),
    '#9fe8ff': t('settings.colors.skyBlue'),
    '#ffc2d8': t('settings.colors.pink'),
  }
  const edges = {
    '#000000': t('settings.colors.black'),
    '#3a2233': t('settings.colors.plum'),
    '#1b2a4a': t('settings.colors.darkBlue'),
    '#ffffff': t('settings.colors.white'),
  }
  const sizes: [number, string][] = [
    [40, t('settings.sizes.small')],
    [50, t('settings.sizes.medium')],
    [60, t('settings.sizes.large')],
    [70, t('settings.sizes.veryLarge')],
  ]
  const look = (subtitleColor: string, subtitleBorder: string, subtitleBack = false) => ({
    subtitleColor,
    subtitleBorder,
    subtitleBack,
  })
  const styles = [
    { name: t('settings.subtitles.classic'), look: look('#ffffff', '#000000') },
    { name: t('settings.colors.yellow'), look: look('#ffe45c', '#000000') },
    { name: t('settings.colors.pink'), look: look('#ffc2d8', '#3a2233') },
    { name: t('settings.subtitles.boxed'), look: look('#ffffff', '#000000', true) },
  ]
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
  const matches = (l: ReturnType<typeof look>) =>
    prefs.subtitleColor === l.subtitleColor &&
    prefs.subtitleBack === l.subtitleBack &&
    (l.subtitleBack || prefs.subtitleBorder === l.subtitleBorder)
</script>

<div class="settings-layout">
  <section>
    <h2>{t('settings.subtitles.language')}</h2>
    <select class="wide" aria-label={t('settings.subtitles.language')} bind:value={prefs.subs}>
      {#each Object.entries(preferred) as [v, n]}<option value={v}>
          {v === 'auto' ? n : t('settings.subtitles.full', { language: n })}
        </option>{/each}<option value="no">{t('settings.subtitles.off')}</option>
    </select>
    <Toggle
      name="subtitleStyle"
      title={t('settings.subtitles.keepStyle')}
      note={t('settings.subtitles.keepStyleNote')}
    />
    <hr />
    <h2>{t(prefs.subtitleStyle ? 'settings.subtitles.unstyled' : 'settings.subtitles.custom')}</h2>
    <div class="choice">
      {t('settings.subtitles.size')}
      <Segments label={t('settings.subtitles.size')} options={sizes} bind:value={prefs.subtitleSize} />
    </div>
    <Swatches label={t('settings.subtitles.color')} options={colors} bind:value={prefs.subtitleColor} />
    <Swatches
      label={t('settings.subtitles.border')}
      options={edges}
      disabled={prefs.subtitleBack}
      bind:value={prefs.subtitleBorder}
    />
    <label>
      {t('settings.subtitles.background')}<input
        type="checkbox"
        role="switch"
        bind:checked={prefs.subtitleBack}
      />
    </label>
  </section>
  <section>
    <h2>{t('settings.preview.title')}</h2>
    <PlayerPreview {prefs} {skin} bar={false} />
    <h2 class="quick">{t('settings.subtitles.presets')}</h2>
    <div class="skins" role="group" aria-label={t('settings.subtitles.presets')}>
      {#each styles as { name, look }}
        <button
          class={{ chosen: matches(look) }}
          aria-pressed={matches(look)}
          onclick={() => Object.assign(prefs, look)}
        >
          <PlayerPreview prefs={{ ...prefs, ...look }} {skin} bar={false} mini />{name}
        </button>
      {/each}
    </div>
  </section>
</div>

<style>
  h2.quick {
    margin: 1.5rem 0 1rem;
  }
</style>
