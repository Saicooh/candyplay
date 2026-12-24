<script lang="ts">
  import { Ellipsis, FolderX, Play, RefreshCw, FolderSearch } from '@lucide/svelte'
  import { arrows } from '../commands/keys'
  import { playOrLocate } from '../commands/playback.svelte'
  import { dayName, hour, progress, remaining, tag } from '../lib/format'
  import type { Series } from '../lib/types'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import Artwork from './Artwork.svelte'
  let { list }: { list: Series[] } = $props()
  const note = (s: Series) =>
    s.status === 'Terminadas'
      ? 'Terminada'
      : s.status === 'Pausadas'
        ? 'En pausa'
        : s.status === 'En curso'
          ? 'Siguiente episodio'
          : 'Pendiente'
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="table" onkeydown={arrows}>
  <div class="table-head">
    <span>Serie</span><span>Episodio</span><span>Progreso</span><span>Última reproducción</span>
  </div>
  {#each list as s (s.title)}
    {const m = $derived(s.current)}
    {const started = $derived(m.position > 0 && !m.watched && s.status !== 'Pausadas')}
    {const action = $derived(library.offline(m) ? 'Reintentar' : m.missing ? 'Localizar' : started ? 'Continuar' : 'Reproducir')}
    <div class="table-row">
      <button data-series={s.title} onclick={() => router.open(s)}>
        <div class="poster"><Artwork item={m} /></div>
        <h3>{s.title}</h3>
      </button>
      <b>{tag(m)}</b>
      <div>
        {#if library.offline(m)}<span class="status offline"><FolderX />Sin conexión</span>
        {:else if m.missing && s.status !== 'Terminadas' && s.status !== 'Pausadas'}<span
            class="status offline"><FolderSearch />Sin archivo</span
          >
        {:else if started}<div class="bar"><i style:width={progress(m) + '%'}></i></div>
          <small>{remaining(m)}</small>
        {:else}<small>{note(s)}</small>{/if}
      </div>
      <small>{s.played ? dayName(s.played) + ', ' + hour(s.played) : 'Sin empezar'}</small>
      <button
        class="icon"
        data-media={m.id}
        title={action}
        aria-label={action + ' ' + s.title}
        onclick={() => playOrLocate(m)}
      >
        {#if library.offline(m)}<RefreshCw />
        {:else if m.missing}<FolderSearch />
        {:else}<Play fill="currentColor" size={18} />{/if}
      </button>
      <button
        class="icon"
        title="Opciones del episodio"
        aria-label={'Opciones de ' + s.title}
        aria-haspopup="menu"
        onclick={(e) => menu.open(e, { m })}
      >
        <Ellipsis />
      </button>
    </div>
  {/each}
</div>
