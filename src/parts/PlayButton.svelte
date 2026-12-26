<script lang="ts">
  import { FolderOpen, RotateCcw, Play, RefreshCw } from '@lucide/svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { t } from '../lib/i18n'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { library } from '../state/library.svelte'
  let { m }: { m: Media } = $props()
  let lost = $derived(library.unavailable(m))
</script>

<button
  class={['btn outline play', { primary: started(m) && !m.watched && !lost }]}
  data-media={m.id}
  onclick={() => playOrLocate(m)}
>
  {#if library.offline(m)}<RefreshCw />{t('actions.retry')}{:else if lost}<FolderOpen />{t(
      'actions.locate',
    )}{:else if m.watched}<RotateCcw />{t('actions.again')}{:else}<Play fill="currentColor" />{m.position
      ? t('actions.resume')
      : t('actions.play')}{/if}
</button>
