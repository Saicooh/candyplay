<script lang="ts">
  import { Play, SkipBack } from '@lucide/svelte'
  import { elsewhere, play } from '../commands/playback.svelte'
  import { clock } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>
  Esta versión dura {clock(Math.round(Math.abs(elsewhere.apart)))}
  {elsewhere.apart > 0 ? 'más' : 'menos'}. Si continúas en el mismo minuto, podrías saltarte o repetir
  una escena.
</p>
<div class="actions end">
  <button class="btn" onclick={() => play(m, { restart: true })}><SkipBack />Desde el principio</button>
  <button class="btn primary" onclick={() => play(m, { at: elsewhere.at })}>
    <Play size={18} fill="currentColor" />Seguir en {clock(elsewhere.at)}
  </button>
</div>
