<script lang="ts">
  import { Play, SkipBack } from '@lucide/svelte'
  import { elsewhere, play } from '../commands/playback.svelte'
  import { clock } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>
  {t(elsewhere.apart > 0 ? 'dialogs.otherVersion.longer' : 'dialogs.otherVersion.shorter', {
    time: clock(Math.round(Math.abs(elsewhere.apart))),
  })}
  {t('dialogs.otherVersion.text')}
</p>
<div class="actions end">
  <button class="btn" onclick={() => play(m, { restart: true, ...elsewhere.privacy })}
    ><SkipBack />{t('dialogs.otherVersion.restart')}</button
  >
  <button class="btn primary" onclick={() => play(m, { at: elsewhere.at, ...elsewhere.privacy })}>
    <Play size={18} fill="currentColor" />{t('dialogs.otherVersion.resume', {
      time: clock(elsewhere.at),
    })}
  </button>
</div>
