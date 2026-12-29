<script lang="ts">
  import { CheckCircle2, Folder, FolderPlus, TriangleAlert } from '@lucide/svelte'
  import LoadingRows from '../parts/LoadingRows.svelte'
  import { adding, browse, confirmFolder, examine } from '../commands/folders.svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
</script>

<b class="caption">{t('dialogs.addFolder.location')}</b>
<div class="location">
  <div class="finder">
    <Folder size={18} /><input
      readonly
      aria-label={t('dialogs.addFolder.location')}
      value={adding.path}
    />
  </div>
  <button class="btn outline" onclick={browse}>{t('dialogs.addFolder.change')}</button>
</div>
<label class="check">
  <input type="checkbox" class="tick" bind:checked={adding.deep} onchange={examine} />{t(
    'dialogs.addFolder.subfolders',
  )}
</label>
<hr />
{#if adding.error}<p class="status offline"><TriangleAlert />{adding.error}</p>
{:else if adding.found}<p class="status reveal"><CheckCircle2 />{adding.found}</p>
{:else}
  <p class="tight" role="status">{t('dialogs.addFolder.searching')}</p>
  <LoadingRows rows={1} />
{/if}
{#if adding.note}<p>{adding.note}</p>{/if}
{#if adding.found}<p>{t('dialogs.addFolder.kept')}</p>{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" disabled={!adding.found && !adding.note} onclick={confirmFolder}>
    <FolderPlus />{t('common.addFolder')}
  </button>
</div>
