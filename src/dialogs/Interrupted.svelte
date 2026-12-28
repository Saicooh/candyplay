<script lang="ts">
  import { ArrowLeft, RotateCcw } from '@lucide/svelte'
  import { interrupted, play, returnTo } from '../commands/playback.svelte'
  import { clock } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>{t('dialogs.interrupted.text')}<br />{t('dialogs.interrupted.kept')}</p>
<div class="actions end">
  <button class="btn" onclick={() => returnTo(m)}><ArrowLeft />{t('dialogs.interrupted.back')}</button>
  <button class="btn primary" onclick={() => play(m, { at: interrupted.at, ...interrupted.privacy })}>
    <RotateCcw />{t('dialogs.interrupted.retry', { time: clock(interrupted.at) })}
  </button>
</div>
