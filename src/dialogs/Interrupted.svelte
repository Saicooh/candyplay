<script lang="ts">
  import { ArrowLeft, RotateCcw } from '@lucide/svelte'
  import { interrupted, play, returnTo } from '../commands/playback.svelte'
  import { clock } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  let m = $derived(dialogs.media!)
</script>

<p>El reproductor se cerró de forma inesperada.<br />Tu progreso sigue guardado.</p>
<div class="actions end">
  <button class="btn" onclick={() => returnTo(m)}><ArrowLeft />Volver a la serie</button>
  <button class="btn primary" onclick={() => play(m, { at: interrupted.at })}>
    <RotateCcw />Reintentar desde {clock(interrupted.at)}
  </button>
</div>
