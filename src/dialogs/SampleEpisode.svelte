<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { chooseFile } from '../commands/open'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<p>{t('dialogs.sample.text')}</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('dialogs.sample.explore')}</button>
  <button class="btn primary" onclick={chooseFile}><FolderOpen />{t('actions.openFile')}</button>
</div>
