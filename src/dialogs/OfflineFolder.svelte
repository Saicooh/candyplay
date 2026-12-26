<script lang="ts">
  import { FolderOpen, RefreshCw } from '@lucide/svelte'
  import { refresh, relocate } from '../commands/folders.svelte'
  import { basename } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  let f = $derived(library.db.folders.find((f) => f.id === dialogs.media?.folder))
</script>

<p>{t('dialogs.offline.text', { folder: f ? basename(f.path) : '' })}</p>
<p>{f?.path}</p>
<div class="actions end">
  <button class="btn" onclick={() => f && relocate(f.id)}
    ><FolderOpen />{t('dialogs.offline.move')}</button
  >
  <button
    class="btn primary"
    onclick={() => {
      dialogs.close()
      if (f) refresh(f.id)
    }}
  >
    <RefreshCw />{t('actions.retry')}
  </button>
</div>
