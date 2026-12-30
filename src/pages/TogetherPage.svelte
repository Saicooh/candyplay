<script lang="ts">
  import { room } from '../state/room.svelte'
  import Entering from '../together/Entering.svelte'
  import Lobby from '../together/Lobby.svelte'
  import Party from '../together/Party.svelte'
</script>

{#if room.on}<Party />{:else if room.view || room.entering}<Entering />{:else}<Lobby />{/if}
