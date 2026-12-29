<script lang="ts">
  import { Minus, Square, X } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { win } from '../state/native'
  let { onclose = () => win?.close() }: { onclose?: () => unknown } = $props()
</script>

{#if win}<div class="window">
    <button aria-label={t('header.minimize')} onclick={() => win?.minimize()}><Minus /></button><button
      aria-label={t('header.maximize')}
      onclick={() => win?.toggleMaximize()}
    >
      <Square size={14} />
    </button><button aria-label={t('common.close')} onclick={onclose}>
      <X />
    </button>
  </div>{/if}
