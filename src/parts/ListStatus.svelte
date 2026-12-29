<script lang="ts">
  import { RefreshCw } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { lists, observeLists } from '../state/tracking.svelte'
  $effect(observeLists)
</script>

{#each lists as list (list.provider)}
  {#if list.accountId && list.error}
    <div class="actions problem" role="alert">
      <span>{list.name} — {list.error}</span>
      <button class="btn outline" onclick={() => list.refresh()}
        ><RefreshCw size={15} />{t('actions.retry')}</button
      >
    </div>
  {:else if list.loading}
    <p role="status">{t('discovery.loading', { service: list.name })}</p>
  {/if}
{/each}

<style>
  .problem,
  p {
    margin: 0 0 1rem;
    font-size: 0.93rem;
    color: var(--secondary);
  }
  .problem {
    color: var(--alert);
    flex-wrap: wrap;
  }
</style>
