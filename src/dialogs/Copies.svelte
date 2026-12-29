<script lang="ts">
  import { FileJson } from '@lucide/svelte'
  import { compareCopy } from '../commands/history'
  import { t } from '../lib/i18n'
  import CopyList from '../parts/CopyList.svelte'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<p>{t('dialogs.copies.text')}</p>
<CopyList copies={dialogs.copies!} onpick={(copy) => compareCopy(copy.name)} />
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn outline" onclick={() => compareCopy()}>
    <FileJson />{t('dialogs.copies.file')}
  </button>
</div>
