<script lang="ts">
  import { FileVideo, FileX, Play } from '@lucide/svelte'
  import { inspect } from '../commands/episodes'
  import { play } from '../commands/playback.svelte'
  import { basename, clock, dirname } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Media } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { files } from '../state/files.svelte'
  import { library } from '../state/library.svelte'
  let m = $derived(dialogs.media!)
  let versions = $derived(m.variants ?? [m])
  $effect(() => {
    // Probe files in sequence to limit concurrent reads on network shares.
    const next = versions.find((v) => !files.asked(v) && !library.unavailable(v))
    if (next && !files.reading) inspect(next)
  })
  const facts = (v: Media) => {
    const info = files.of(v)
    return [
      library.unavailable(v) ? t('dialogs.versions.unavailable') : info?.height ? info.height + 'p' : '',
      v.duration ? clock(v.duration) : '',
      dirname(v.path).split(/[/\\]/).slice(-2).join(' / '),
    ].filter(Boolean)
  }
</script>

<p>{t('dialogs.versions.text')}</p>
<ul class="list">
  {#each versions as v (v.id)}
    <li>
      {#if library.unavailable(v)}<FileX />{:else}<FileVideo />{/if}
      <div class="grow">
        <h3>{basename(v.path)}</h3>
        <p class="inline-facts" title={v.path}>
          {#each facts(v) as fact}<span>{fact}</span>{/each}
        </p>
      </div>
      <button
        class={['btn', { primary: v.id === m.id }]}
        disabled={library.unavailable(v)}
        onclick={() => play(v)}
      >
        <Play size={18} fill="currentColor" />{t('dialogs.versions.open')}
      </button>
    </li>
  {/each}
</ul>
