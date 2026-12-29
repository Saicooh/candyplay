<script lang="ts">
  import { LayoutGrid, List } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  let { listing, choose }: { listing: boolean; choose: (listing: boolean) => void } = $props()
</script>

<div class="layouts">
  <button
    class={['icon', { current: !listing }]}
    onclick={() => choose(false)}
    title={t('library.grid')}
    aria-pressed={!listing}
    aria-label={t('library.grid')}
  >
    <LayoutGrid fill={!listing ? 'currentColor' : 'none'} />
  </button>
  <button
    class={['icon', { current: listing }]}
    onclick={() => choose(true)}
    title={t('library.list')}
    aria-pressed={listing}
    aria-label={t('library.list')}
  >
    <List />
  </button>
</div>
