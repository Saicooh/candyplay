<script lang="ts">
  import { CheckCircle2, Clock3, Ellipsis, Eye, FolderX, TriangleAlert } from '@lucide/svelte'
  import { details } from '../commands/episodes'
  import { demoDetails } from '../lib/example'
  import { basename, clock, episodeName, progress, reached } from '../lib/format'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import PlayButton from './PlayButton.svelte'
  import Still from './Still.svelte'
  let { m, now }: { m: Media; now: boolean } = $props()
  let veiled = $derived(router.hidden(m))
  let known = $derived(m.id < 0 && !veiled && m.title === 'Frieren' && demoDetails[m.episode]?.title)
  let time = $derived(
    m.position && !m.watched && m.duration
      ? reached(m)
      : m.duration
        ? clock(m.duration)
        : 'Duración desconocida',
  )
</script>

<div class={['episode row', { now }]}>
  <span class="number">{String(m.episode).padStart(2, '0')}</span>
  <Still {m} hidden={veiled} />
  <div class="grow">
    <h3>{known || episodeName(m)}</h3>
    <p title={veiled ? '' : m.path}>
      {time}{m.variants ? ` · ${m.variants.length} versiones` : ''}{veiled || m.id < 0
        ? ''
        : ' · ' + basename(m.path)}
    </p>
  </div>
  <span class={['status', { muted: !started(m), running: !m.watched && started(m) }]}>
    {#if m.watched}<CheckCircle2 />Visto{:else}<Clock3 />{started(m) ? 'En curso' : 'Pendiente'}{/if}
  </span>
  <div class="extra">
    {#if library.unavailable(m)}<span class="status offline">
        {#if library.offline(m)}<FolderX />Sin conexión{:else}<TriangleAlert />Sin archivo{/if}
      </span>{:else if veiled}<button onclick={() => details(m)}>
        <Eye size={17} />Revelar detalles
      </button>{:else if !m.watched && m.duration && m.position}<div class="bar">
        <i style:width={progress(m) + '%'}></i>
      </div>{/if}
  </div>
  <PlayButton {m} />
  <button
    class="icon"
    aria-label={'Opciones del episodio ' + m.episode}
    onclick={(e) => menu.open(e, { m })}
  >
    <Ellipsis />
  </button>
</div>
