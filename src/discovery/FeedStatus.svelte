<script lang="ts">
  import { Clock3, RefreshCw } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import type { Resource } from './state.svelte'
  let { resource, service = 'AniList' }: { resource: Resource<unknown>; service?: string } = $props()
</script>

{#if resource.error || resource.slow}
  <div class="reveal">
    {#if resource.slow}<Clock3 size={18} />{/if}
    <span role="status">{resource.error || t('discovery.slow', { service })}</span>
    <button onclick={resource.retry}><RefreshCw size={17} />{t('actions.retry')}</button>
  </div>
{:else if resource.busy}
  <span role="status" aria-label={t('discovery.loading', { service })}></span>
{/if}

<style>
  div {
    margin: 1rem 0;
    padding: 0.85rem 1rem;
    border-radius: 0.7rem;
    background: var(--control);
    display: flex;
    align-items: center;
    gap: 0.75rem;
    color: var(--secondary);
    flex-wrap: wrap;
  }
  div span {
    flex: 1 1 12rem;
  }
  button {
    color: var(--accent);
    min-height: 1.8rem;
  }
</style>
