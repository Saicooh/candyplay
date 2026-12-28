<script lang="ts">
  import { t } from '../lib/i18n'
  import { preferred } from '../lib/tracks'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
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
  const sizes = [
    t('settings.sizes.small'),
    t('settings.sizes.medium'),
    t('settings.sizes.large'),
    t('settings.sizes.veryLarge'),
  ]
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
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
    <label>
      {t('settings.subtitles.size')}<select bind:value={prefs.subtitleSize}>
        {#each [40, 50, 60, 70] as s, i}<option value={s}>{sizes[i]}</option>{/each}
      </select>
    </label>
    <label>
      {t('settings.subtitles.color')}<select
        class="swatches"
        style:--swatch={prefs.subtitleColor}
        bind:value={prefs.subtitleColor}
      >
        {#each Object.entries(colors) as [v, n]}<option value={v} style:--swatch={v}>{n}</option>{/each}
      </select>
    </label>
    <label>
      {t('settings.subtitles.border')}<select
        class="swatches"
        style:--swatch={prefs.subtitleBorder}
        bind:value={prefs.subtitleBorder}
        disabled={prefs.subtitleBack}
      >
        {#each Object.entries(edges) as [v, n]}<option value={v} style:--swatch={v}>{n}</option>{/each}
      </select>
    </label>
  </section>
  <section>
    <h2>{t('settings.preview.title')}</h2>
    <PlayerPreview {prefs} {skin} bar={false} />
    <label>
      {t('settings.subtitles.background')}<input
        type="checkbox"
        role="switch"
        bind:checked={prefs.subtitleBack}
      />
    </label>
  </section>
</div>
