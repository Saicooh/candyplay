<script lang="ts">
  import { LoaderCircle, X } from '@lucide/svelte'
  import { notices } from '../state/notices.svelte'
</script>

{#if notices.text || notices.busy}
  <div role="status" class="toast">
    {#if notices.busy}<LoaderCircle />{notices.busy}{:else}{notices.text}<button
        aria-label="Descartar"
        onclick={() => (notices.text = '')}
      >
        <X />
      </button>{/if}
  </div>
{/if}
