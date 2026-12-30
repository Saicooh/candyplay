<script lang="ts">
  import { LoaderCircle, X } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { leave } from '../parts/motion'
  import { notices } from '../state/notices.svelte'
  import RoomNotice from './RoomNotice.svelte'
  import SyncNotice from './SyncNotice.svelte'
</script>

{#if notices.text || notices.busy}
  <div role="status" class="toast" out:leave>
    {#if notices.busy}<LoaderCircle />{notices.busy}{:else}{notices.text}<button
        aria-label={t('app.dismiss')}
        onclick={() => (notices.text = '')}
      >
        <X />
      </button>{/if}
  </div>
{:else}
  <RoomNotice><SyncNotice /></RoomNotice>
{/if}
