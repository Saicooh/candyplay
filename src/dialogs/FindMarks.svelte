<script lang="ts">
  import { AudioLines, RotateCcw } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { filesOf, findMarks, stopListening } from '../commands/sound'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Marked } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'
  const m = dialogs.media!
  // La temporada que se está viendo en la ficha, no la del episodio en curso.
  const season = router.selected ? router.season : m.season
  let episodes = $derived(
    (library.ownerOf(m)?.items ?? []).filter((e) => e.season === season && !library.unavailable(e)),
  )
  let found = $state.raw<Map<number, Marked>>()
  let heard = $state.raw<[done: number, total: number]>()
  let running = $derived(!!heard)
  const count = (kind: 'intro' | 'ending') => episodes.filter((e) => found?.get(e.id)?.[kind]).length
  const span = (s?: [number, number] | null) => (s ? clock(s[0]) + ' – ' + clock(s[1]) : '—')
  async function search(again: boolean) {
    if (m.id < 0) {
      dialogs.close()
      notices.show(t('dialogs.marks.sample'))
      return
    }
    heard = [0, 0]
    found = await findMarks(episodes, again, (...now) => (heard = now))
    heard = undefined
    await tick()
    dialogs.element.querySelector<HTMLElement>('.actions .primary')?.focus()
  }
  $effect(() => {
    // Cerrar el diálogo detiene la búsqueda.
    const stop = () => running && stopListening()
    dialogs.element.addEventListener('close', stop)
    return () => dialogs.element.removeEventListener('close', stop)
  })
</script>

<p class="crumbs">{m.title} / {seasonName(season)}</p>
{#if heard}
  <p role="status">
    {!heard[1]
      ? t('dialogs.marks.starting')
      : heard[0] < heard[1]
        ? t('dialogs.marks.listening', { done: heard[0], n: heard[1] })
        : t('dialogs.marks.comparing')}
  </p>
  <div class="bar wide"><i style:width={(100 * heard[0]) / (heard[1] || 1) + '%'}></i></div>
{:else if found}
  <p role="status">
    {#if count('intro') || count('ending')}
      {t('dialogs.marks.found', {
        intros: count('intro'),
        endings: count('ending'),
        n: episodes.length,
      })}
    {:else}{t('dialogs.marks.none')}{/if}
  </p>
  <table>
    <thead>
      <tr>
        <th>{t('fields.episode')}</th>
        <th>{t('dialogs.marks.intro')}</th>
        <th>{t('dialogs.marks.ending')}</th>
      </tr>
    </thead>
    <tbody>
      {#each episodes as e (e.id)}
        {const marks = $derived(found.get(e.id))}
        <tr>
          <td>{episodeName(e)}</td>
          {#if marks?.failed}<td colspan="2">{t('dialogs.marks.failed')}</td>
          {:else}<td>{span(marks?.intro)}</td><td>{span(marks?.ending)}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
{:else if episodes.length > 1}
  <p>{t('dialogs.marks.text', { n: filesOf(episodes).length })}</p>
  {#if episodes.length === 2}<p>{t('dialogs.marks.onlyTwo')}</p>{/if}
{:else}
  <p>{t('dialogs.marks.needTwo')}</p>
{/if}
<div class="actions end">
  {#if found}
    <button class="btn plain" onclick={() => search(true)}
      ><RotateCcw />{t('dialogs.marks.again')}</button
    >
    <button class="btn primary" onclick={dialogs.close}>{t('dialogs.marks.done')}</button>
  {:else}
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    {#if episodes.length > 1}
      <button class="btn primary" disabled={running} onclick={() => search(false)}>
        <AudioLines />{t('dialogs.marks.search')}
      </button>
    {/if}
  {/if}
</div>
