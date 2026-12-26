<script lang="ts">
  import { FolderX } from '@lucide/svelte'
  import { description, progress } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  let { s, plain = false }: { s: Series; plain?: boolean } = $props()
  let m = $derived(s.current)
</script>

<button class="card" data-series={s.title} onclick={() => router.open(s)}>
  <div class="poster">
    <Artwork item={m} />
    {#if !plain}
      {#if library.offline(m)}<span class="badge"><FolderX size={15} />{t('episode.offline')}</span>{/if}
      {#if m.position && !m.watched}<div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
    {/if}
  </div>
  <div class="info">
    <h3 title={s.title}>{s.title}</h3>
    <p>{description(s)}</p>
  </div>
</button>
