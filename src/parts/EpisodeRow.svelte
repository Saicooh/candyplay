<script lang="ts">
  import { CheckCircle2, Clock3, Ellipsis, Eye, FolderX, TriangleAlert } from '@lucide/svelte'
  import { details } from '../commands/episodes'
  import { artwork } from '../state/artwork.svelte'
  import { clock, episodeName, progress, reached } from '../lib/format'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import PlayButton from './PlayButton.svelte'
  import Still from './Still.svelte'
  let { m, now }: { m: Media; now: boolean } = $props()
  let veiled = $derived(router.hidden(m))
  let known = $derived(!veiled && artwork.detail(m)?.title)
  let time = $derived(
    m.position && !m.watched && m.duration ? reached(m) : m.duration ? clock(m.duration) : '',
  )
</script>

<div class={['episode row', { now }]}>
  <span class="number">{String(m.episode).padStart(2, '0')}</span>
  <Still {m} hidden={veiled} />
  <div class="grow">
    <h3>{known || episodeName(m)}</h3>
    {#if time || m.variants}
      <p title={veiled ? '' : m.path}>
        {time}{m.variants ? `${time ? ' · ' : ''}${m.variants.length} versiones` : ''}
      </p>
    {/if}
  </div>
  {#if library.unavailable(m)}
    <span class="status offline">
      {#if library.offline(m)}<FolderX />Sin conexión{:else}<TriangleAlert />Sin archivo{/if}
    </span>
  {:else}
    <span class={['status', { muted: !started(m), running: !m.watched && started(m) }]}>
      {#if m.watched}<CheckCircle2 />Visto{:else}<Clock3 />{started(m) ? 'En curso' : 'Pendiente'}{/if}
    </span>
  {/if}
  <div class="extra">
    {#if veiled && !library.unavailable(m)}<button onclick={() => details(m)}>
        <Eye size={17} />Revelar detalles
      </button>{:else if !m.watched && m.duration && m.position}<div class="bar">
        <i style:width={progress(m) + '%'}></i>
      </div>{/if}
  </div>
  <PlayButton {m} />
  <button
    class="icon"
    aria-label={'Opciones del episodio ' + m.episode}
    title="Opciones del episodio"
    aria-haspopup="menu"
    onclick={(e) => menu.open(e, { m })}
  >
    <Ellipsis />
  </button>
</div>
