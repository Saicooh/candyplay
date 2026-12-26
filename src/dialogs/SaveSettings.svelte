<script lang="ts">
  import { ArrowLeft, Check } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
</script>

{#each preferences.changes as line}<p class="tight">{line}</p>{/each}
<div class="actions end">
  <button class="btn plain first" onclick={dialogs.close}
    ><ArrowLeft />{t('dialogs.saveSettings.edit')}</button
  >
  <button class="btn outline" onclick={() => router.settle(false)}
    >{t('dialogs.saveSettings.discard')}</button
  >
  <button class="btn primary" onclick={() => router.settle(true)}><Check />{t('common.save')}</button>
</div>
