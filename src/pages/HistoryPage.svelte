<script lang="ts">
  import { ChartNoAxesColumn, CheckCircle2, Download, Ellipsis, History, Upload } from '@lucide/svelte'
  import { readCopy, saveCopy } from '../commands/history'
  import { chooseFile } from '../commands/open'
  import { dayName, hour, place, progress, reached, seen } from '../lib/format'
  import { t } from '../lib/i18n'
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
  <h1>{t('places.history')}</h1>
  <button
    class="icon"
    aria-label={t('lists.stats')}
    title={t('lists.stats')}
    onclick={() => {
      router.go('lists')
      router.stats = true
    }}><ChartNoAxesColumn /></button
  >
  {#if history.length}<select
      class="sort"
      aria-label={t('history.period')}
      bind:value={router.days}
      onchange={() => (router.rows = PAGE)}
    >
      <option value={7}>{t('history.week')}</option>
      <option value={30}>{t('history.month')}</option>
      <option value={0}>{t('history.all')}</option>
    </select>
    <button class="icon" aria-label={t('history.saveLong')} title={t('history.save')} onclick={saveCopy}>
      <Download />
    </button>{/if}
  <button
    class="icon"
    aria-label={t('history.restoreLong')}
    title={t('history.restore')}
    onclick={readCopy}
  >
    <Upload />
  </button>
</div>
{#each shown as m, i (m.id)}
  {#if !i || dayName(seen(m)) !== dayName(seen(shown[i - 1]))}<h2 class="date">
      {dayName(seen(m))}
    </h2>{/if}
  <div class="row history">
    <time>{hour(seen(m))}</time>
    <Still {m} hidden={router.hidden(m)} />
    <button
      class="grow"
      data-history={m.id}
      onclick={() => {
        const s = library.ownerOf(m)
        if (s) router.open(s, m)
      }}
    >
      <h3>{m.title}</h3>
      <p>{place(m)}</p>
    </button>
    <div class="extra">
      {#if m.watched}<span class="status"><CheckCircle2 />{t('episode.watched')}</span
        >{:else if m.duration}{reached(m)}
        <div class="bar"><i style:width={progress(m) + '%'}></i></div>{/if}
    </div>
    <PlayButton {m} />
    <button
      class="icon"
      aria-label={t('menus.of', { title: m.title + ', ' + place(m) })}
      title={t('menus.episode')}
      aria-haspopup="menu"
      onclick={(e) => menu.open(e, { m })}
    >
      <Ellipsis />
    </button>
  </div>
{:else}
  <div class="empty">
    <History />
    {#if history.length}
      <h2>{t('history.noneInPeriod')}</h2>
      <button class="btn" onclick={() => (router.days = 0)}>{t('history.viewAll')}</button>
    {:else}
      <h2>{t('history.empty')}</h2>
      {#if library.series.length}
        <button class="btn" onclick={() => router.go('library')}>{t('history.toLibrary')}</button>
      {:else}
        <button class="btn primary" onclick={chooseFile}>{t('actions.openFile')}</button>
      {/if}
    {/if}
  </div>
{/each}
{#if shown.length < list.length}{#key shown.length}<More
      onmore={() => (router.rows += PAGE)}
    />{/key}{/if}
