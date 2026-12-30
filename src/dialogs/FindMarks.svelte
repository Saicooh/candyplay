<script lang="ts">
  import { AudioLines, RotateCcw } from '@lucide/svelte'
  import { onMount, tick } from 'svelte'
  import LoadingRows from '../parts/LoadingRows.svelte'
  import { filesOf, findMarks, savedMarks, stopListening } from '../commands/sound'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { readSeriesSkips, saveSeriesSkips, skipKinds, type SkipKind } from '../lib/seriesSkips'
  import type { Marked } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  const m = dialogs.media!
  let modes = $state(readSeriesSkips(m))
  function defaultLabel(kind: SkipKind) {
    const prefs = preferences.saved
    const auto = kind === 'intro' ? prefs.autoSkipIntro : prefs.autoSkipEnding
    return t('dialogs.marks.inherit', {
      mode: t(auto ? 'dialogs.marks.auto' : 'dialogs.marks.manual'),
    })
  }
  function changeMode(kind: SkipKind, select: HTMLSelectElement) {
    const next = { ...modes, [kind]: select.value }
    try {
      saveSeriesSkips(m, next)
      modes = next
    } catch (e) {
      select.value = modes[kind]
      notices.fail(e)
    }
  }
  const season = router.selected ? router.season : m.season
  const turn = dialogs.turn
  let all = $derived((library.ownerOf(m)?.items ?? []).filter((e) => e.season === season))
  let episodes = $derived(all.filter((e) => !library.unavailable(e)))
  let loading = $state(m.id > 0)
  let found = $state.raw<Map<number, Marked>>()
  let results = $derived(
    all
      .filter((e) => found?.has(e.id) || !library.unavailable(e))
      .map((e) => ({ e, marks: found?.get(e.id) })),
  )
  let readable = $derived(results.filter(({ marks }) => marks?.failed === false).length)
  let pending = $derived(episodes.some((e) => !found?.has(e.id)))
  let heard = $state.raw<[done: number, total: number]>()
  let running = $derived(!!heard)
  let skipped = $derived(all.length - (running ? episodes.length : results.length))
  const count = (kind: 'intro' | 'ending') => results.filter(({ marks }) => marks?.[kind]).length
  const span = (s?: [number, number] | null) => (s ? clock(s[0]) + ' – ' + clock(s[1]) : '—')
  async function focusAction() {
    await tick()
    if (dialogs.turn === turn && dialogs.element.open)
      dialogs.element.querySelector<HTMLElement>('.actions .primary')?.focus({ preventScroll: true })
  }
  onMount(async () => {
    if (!loading) return
    try {
      found = await savedMarks(all)
    } catch (e) {
      notices.fail(e)
    } finally {
      loading = false
    }
    await focusAction()
  })
  async function search(again: boolean) {
    if (running || loading) return
    if (m.id < 0) {
      dialogs.close()
      notices.show(t('dialogs.marks.sample'))
      return
    }
    heard = [0, 0]
    try {
      const next = await findMarks(episodes, again, (...now) => {
        if (heard && now[0] >= heard[0]) heard = now
      })
      if (next) found = new Map([...(found ?? []), ...next])
    } finally {
      heard = undefined
    }
    await focusAction()
  }
  $effect(() => {
    const stop = () => running && stopListening()
    dialogs.element.addEventListener('close', stop)
    return () => dialogs.element.removeEventListener('close', stop)
  })
</script>

{#if m.seriesId != null}
  <fieldset class="series-skips">
    <legend>{t('dialogs.marks.series')}</legend>
    {#each skipKinds as kind}
      <label>
        {t(`dialogs.marks.${kind}`)}
        <select value={modes[kind]} onchange={(event) => changeMode(kind, event.currentTarget)}>
          <option value="default">{defaultLabel(kind)}</option>
          <option value="auto">{t('dialogs.marks.auto')}</option>
          <option value="manual">{t('dialogs.marks.manual')}</option>
        </select>
      </label>
    {/each}
  </fieldset>
  {#if !preferences.saved.skipIntro}<p>{t('dialogs.marks.disabled')}</p>{/if}
{/if}
<p class="crumbs">{m.title} / {seasonName(season)}</p>
{#if skipped && !loading}<p class="tight">{t('dialogs.marks.skipped', { n: skipped })}</p>{/if}
{#if loading}
  <p role="status">{t('dialogs.marks.loading')}</p>
  <LoadingRows columns={3} rows={Math.min(6,all.length)} />
{:else if heard}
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
        n: readable,
      })}
    {:else if readable < 2 && results.some(({ marks }) => marks?.failed)}
      {t('dialogs.marks.notEnoughAudio')}
    {:else}{t('dialogs.marks.none')}{/if}
  </p>
  <div class="marks-table reveal">
    <table>
      <thead>
        <tr>
          <th>{t('fields.episode')}</th>
          <th>{t('dialogs.marks.intro')}</th>
          <th>{t('dialogs.marks.ending')}</th>
        </tr>
      </thead>
      <tbody>
        {#each results as { e, marks } (e.id)}
          <tr>
            <td>{episodeName(e)}</td>
            {#if !marks}<td class="pending" colspan="2">{t('dialogs.marks.pending')}</td>
            {:else if marks.failed}<td colspan="2">{t('dialogs.marks.failed')}</td>
            {:else}<td>{span(marks.intro)}</td><td>{span(marks.ending)}</td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else if episodes.length > 1}
  <p>{t('dialogs.marks.text', { n: filesOf(episodes).length })}</p>
  {#if episodes.length === 2}<p>{t('dialogs.marks.onlyTwo')}</p>{/if}
{:else}
  <p>{t('dialogs.marks.needTwo')}</p>
{/if}
<div class="actions end marks">
  {#if found && !running}
    {#if episodes.length > 1}
      <button class="btn plain first" onclick={() => search(true)}
        ><RotateCcw />{t('dialogs.marks.again')}</button
      >
      {#if pending}
        <button class="btn" onclick={() => search(false)}>
          <AudioLines />{t('dialogs.marks.complete')}
        </button>
      {/if}
    {/if}
    <button class="btn primary" onclick={dialogs.close}>{t('dialogs.marks.done')}</button>
  {:else}
    <button class="btn plain" onclick={dialogs.close}
      >{t(running ? 'common.cancel' : 'common.close')}</button
    >
    {#if episodes.length > 1 && !running && !loading}
      <button class="btn primary" onclick={() => search(false)}>
        <AudioLines />{t('dialogs.marks.search')}
      </button>
    {/if}
  {/if}
</div>

<style>
  .series-skips {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    gap: 0.75rem;
    margin-bottom: 1rem;
  }
  .series-skips select {
    width: 100%;
  }
  :global(dialog[open]):has(.marks-table) {
    display: flex;
    flex-direction: column;
  }
  .marks-table {
    min-height: 6rem;
    max-height: 48dvh;
    overflow: auto;
    scrollbar-width: thin;
    font-variant-numeric: tabular-nums;
  }
  .marks-table table {
    margin: 0;
  }
  .marks-table th {
    position: sticky;
    top: 0;
    background: var(--panel);
  }
  .marks-table th,
  .marks-table td {
    border: 0;
    white-space: nowrap;
  }
  .marks-table tbody tr:hover {
    background: var(--hover);
  }
  .pending {
    color: var(--muted);
  }
  .actions.end.marks {
    padding-top: 0;
    border: 0;
    flex-wrap: wrap;
  }
  @media (max-height: 550px) {
    p {
      margin-bottom: 0.6rem;
    }
    .actions.end.marks {
      margin-top: 0.8rem;
    }
  }
</style>
