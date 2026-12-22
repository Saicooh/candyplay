<script lang="ts">
  import { CheckCircle2, Download, Ellipsis, History, Upload } from '@lucide/svelte'
  import { readCopy, saveCopy } from '../commands/history'
  import { dayName, hour, place, progress, reached, seen } from '../lib/format'
  import More from '../parts/More.svelte'
  import PlayButton from '../parts/PlayButton.svelte'
  import Still from '../parts/Still.svelte'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { PAGE, router } from '../state/router.svelte'
  let history = $derived(library.episodes.filter(seen).sort((a, b) => seen(b) - seen(a)))
  let list = $derived.by(() => {
    const since = router.days ? Date.now() - router.days * 86400000 : 0
    return history.filter((m) => seen(m) > since)
  })
  let shown = $derived(list.slice(0, router.rows))
</script>

<div class="heading">
  <h1>Historial</h1>
  {#if history.length}<select
      class="sort"
      aria-label="Periodo"
      bind:value={router.days}
      onchange={() => (router.rows = PAGE)}
    >
      <option value={7}>Últimos 7 días</option><option value={30}>Últimos 30 días</option><option
        value={0}
      >
        Todo
      </option>
    </select>
    <button
      class="icon"
      aria-label="Guardar una copia del historial"
      title="Guardar una copia"
      onclick={saveCopy}
    >
      <Download />
    </button>{/if}
  <button
    class="icon"
    aria-label="Restaurar una copia del historial"
    title="Restaurar una copia"
    onclick={readCopy}
  >
    <Upload />
  </button>
</div>
{#each shown as m, i (m.id)}
  {const day = $derived(dayName(seen(m)))}
  {#if !i || day !== dayName(seen(shown[i - 1]))}<h2 class="date">{day}</h2>{/if}
  <div class="row history">
    <time>{hour(seen(m))}</time>
    <Still {m} cover />
    <button
      class="grow"
      onclick={() => {
        const s = library.ownerOf(m)
        if (s) router.open(s)
      }}
    >
      <h3>{m.title}</h3>
      <p>{place(m)}</p>
    </button>
    <div class="extra">
      {#if m.watched}<span class="status"><CheckCircle2 />Visto</span>{:else if m.duration}{reached(m)}
        <div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
    </div>
    <PlayButton {m} />
    <button
      class="icon"
      aria-label={'Opciones de ' + m.title + ', ' + place(m)}
      onclick={(e) => menu.open(e, { m })}
    >
      <Ellipsis />
    </button>
  </div>
{:else}
  <div class="empty">
    <History />
    {#if history.length}
      <h2>Sin reproducciones en este periodo</h2>
      <button class="btn" onclick={() => (router.days = 0)}>Ver todo el historial</button>
    {:else}
      <h2>Aún no has visto ningún episodio</h2>
      <p>Aquí podrás retomar tus últimas reproducciones.</p>
      <button class="btn" onclick={() => router.go('Biblioteca')}>Ir a mi biblioteca</button>
    {/if}
  </div>
{/each}
{#if shown.length < list.length}{#key shown.length}<More
      onmore={() => (router.rows += PAGE)}
    />{/key}{/if}
