<script lang="ts">
  import { rename } from '../commands/episodes'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  const m = dialogs.media!
  let title = $state(m.title)
  let other = $derived(library.titles.mergeTarget(title, m.title))
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    rename(m, other?.title ?? title.trim())
  }}
>
  <label>{t('dialogs.rename.name')}<input required maxlength={120} bind:value={title} /></label>
  <p>
    {other ? t('dialogs.rename.joins', { title: other.title }) : t('dialogs.rename.text')}
  </p>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" type="submit" disabled={!title.trim() || title.trim() === m.title}>
      {t(other ? 'dialogs.rename.join' : 'dialogs.saveChanges')}
    </button>
  </div>
</form>
