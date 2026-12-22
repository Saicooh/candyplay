<script lang="ts">
  import { ArrowLeft, Check } from '@lucide/svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
</script>

{#each preferences.changes as line}<p class="tight">{line}</p>{/each}
<div class="actions end">
  <button class="btn plain first" onclick={dialogs.close}><ArrowLeft />Seguir editando</button>
  <button class="btn outline" onclick={() => router.settle(false)}>Descartar</button>
  <button class="btn primary" onclick={() => router.settle(true)}><Check />Guardar</button>
</div>
