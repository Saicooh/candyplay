<script lang="ts">
  import { ArrowLeft, Check } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { onclose }: { onclose: () => void } = $props()
  let prefs = $derived(preferences.draft!)
  let candidate = $state(preferences.draft!.skin)
  function use() {
    prefs.skin = candidate
    prefs.skinAuto = false
    onclose()
  }
</script>

<button class="back" onclick={onclose}><ArrowLeft />{t('settings.sections.appearance')}</button>
<div class="heading skins-title">
  <h1>{t('settings.appearance.playerStyle')}</h1>
</div>
<div class="skins" role="radiogroup" aria-label={t('settings.appearance.playerStyle')}>
  {#each Object.entries(skins) as [id, name]}
    <label class={[{ chosen: candidate === id }]}>
      <PlayerPreview {prefs} skin={id} wide />
      <span><input type="radio" name="skin" value={id} bind:group={candidate} />{name}</span>
    </label>
  {/each}
</div>
<div class="settings-foot">
  <span>{skins[candidate]}</span>
  <div class="actions">
    <button class="btn plain" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn primary" onclick={use}>
      <Check />{t('settings.appearance.useStyle')}
    </button>
  </div>
</div>
