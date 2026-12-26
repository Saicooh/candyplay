<script lang="ts">
  import { forget } from '../commands/folders.svelte'
  import { basename } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<p>{t('dialogs.forgetFolder.text', { folder: basename(dialogs.folder!.path) })}</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button><button
    class="btn primary"
    onclick={() => forget(dialogs.folder!.id)}
  >
    {t('dialogs.forgetFolder.confirm')}
  </button>
</div>
