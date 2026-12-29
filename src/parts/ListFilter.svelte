<script lang="ts">
  import { t } from '../lib/i18n'
  import { lists } from '../state/tracking.svelte'
  import { library } from '../state/library.svelte'
  import type { Filter } from '../discovery/filter'
  let { value = $bindable(), onchange }: { value: Filter; onchange?: () => void } = $props()
  let connected = $derived(lists.some((l) => l.accountId))
  $effect(() => {
    if (!connected && (value === 'mine' || value === 'outside')) value = 'all'
    if (value === 'available' && !library.visible.length) value = 'all'
  })
</script>

{#if connected || library.visible.length}
  <select aria-label={t('lists.filter')} bind:value {onchange}>
    <option value="all">{t('filters.all')}</option>
    {#if connected}
      <option value="mine">{t('lists.mine')}</option>
      <option value="outside">{t('lists.outside')}</option>
    {/if}
    {#if library.visible.length}<option value="available">{t('lists.available')}</option>{/if}
  </select>
{/if}
