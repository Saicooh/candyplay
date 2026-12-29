<script lang="ts">
  import { RefreshCw } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  let { resource }: { resource: { busy: boolean; error: string; retry: () => void } } = $props()
</script>

{#if resource.busy}
  <span role="status" aria-label={t('discovery.loading')}></span>
{:else if resource.error}
  <div role="status">
    {resource.error}<button onclick={resource.retry}><RefreshCw size={17} />{t('actions.retry')}</button>
  </div>
{/if}

<style>
  div {
    margin: 1.65rem 0;
    display: flex;
    align-items: center;
    gap: 1rem;
    color: var(--muted);
    flex-wrap: wrap;
  }
  button {
    color: var(--accent);
  }
</style>
