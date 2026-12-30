<script lang="ts">
  import { ArrowLeft, RotateCcw } from '@lucide/svelte'
  import { interrupted, play, returnTo } from '../commands/playback.svelte'
  import { join } from '../commands/room.svelte'
  import { clock } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { room } from '../state/room.svelte'
  let m = $derived(dialogs.media!)

  function retry() {
    if (!interrupted.room || !room.on) return void play(m, { at: interrupted.at, ...interrupted.same })
    // The others may be at another point, or watching another episode.
    dialogs.close()
    join()
  }
</script>

<p>{t('dialogs.interrupted.text')}<br />{t('dialogs.interrupted.kept')}</p>
<div class="actions end">
  <button class="btn" onclick={() => returnTo(m)}><ArrowLeft />{t('dialogs.interrupted.back')}</button>
  <button class="btn primary" onclick={retry}>
    <RotateCcw />{t('dialogs.interrupted.retry', { time: clock(interrupted.at) })}
  </button>
</div>
