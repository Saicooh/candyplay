<script lang="ts">
  import { Download } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { updates } from '../state/updates.svelte'
  let { found, progress } = $derived(updates)
</script>

<p>
  {t('dialogs.update.text', { version: found?.version ?? '', current: found?.currentVersion ?? '' })}
</p>
{#if progress === undefined}
  <p>{t('dialogs.update.note')}</p>
{:else}
  <p role="status">{t('dialogs.update.downloading')}</p>
  <div class="bar wide"><i style:width={100 * progress + '%'}></i></div>
{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('dialogs.update.later')}</button>
  <button class="btn primary" disabled={progress !== undefined} onclick={updates.install}
    ><Download />{t('updates.install')}</button
  >
</div>
