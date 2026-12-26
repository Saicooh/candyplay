<script lang="ts">
  import { change } from '../commands/episodes'
  import { basename } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>
  {m.variants
    ? t('dialogs.remove.version', { file: basename(m.path), n: m.variants.length - 1 })
    : t(m.unsure ? 'dialogs.remove.file' : 'dialogs.remove.episode', { file: basename(m.path) })}
  {t('dialogs.remove.kept')}
</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" onclick={() => change(m.id, { action: 'remove' })}>
    {t('dialogs.remove.confirm')}
  </button>
</div>
