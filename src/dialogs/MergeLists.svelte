<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { CircleCheck, LoaderCircle } from '@lucide/svelte'
  import { load } from '../discovery/api'
  import { t } from '../lib/i18n'
  import {
    compareLists,
    localMatches,
    seasons,
    sources,
    changesFor,
    advances,
    type Comparison,
    type Source,
  } from '../lib/compare'
  import type { ListChange } from '../lib/merge'
  import { seasonName } from '../lib/format'
  import { library } from '../state/library.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { imports, lists, trackers } from '../state/tracking.svelte'
  const label = (s: Source) => (s === 'local' ? 'Candyplay' : trackers[s].name)

  const accounts = { mal: trackers.mal.accountId!, anilist: trackers.anilist.accountId! }
  let controller: AbortController
  let phase = $state<'loading' | 'preview' | 'saving' | 'done'>('loading')
  let rows = $state<Comparison[]>([])
  let local = $derived(library.sample ? [] : seasons(library.visible, artwork.of))
  /** Places the user doesn't want to change. */
  let skip = $state<Source[]>([])
  const actionable = (row: Comparison) => {
    const { remote, incoming } = changesFor(row, skip)
    return !!(remote.length || incoming.length)
  }
  let eligible = $derived(rows.filter(actionable))
  let selected = $derived(eligible.filter((row) => row.selected))
  let places = $derived(
    sources.map((source) => {
      const changes = rows.filter((row) => row.selected).map((row) => changesFor(row))
      if (source === 'local') {
        const counts = changes.map((c) => c.incoming.length).filter(Boolean)
        return { source, series: counts.length, episodes: counts.reduce((sum, n) => sum + n, 0) }
      }
      const series = changes.filter((c) => c.remote.some((r) => r.provider === source)).length
      return { source, series, episodes: 0 }
    }),
  )
  function describe({ provider, before, after }: ListChange) {
    const status = t(`dialogs.activity.states.${after.status}`)
    if (!before) return t('dialogs.merge.add', { service: label(provider), status, n: after.progress })
    const from = t(`dialogs.activity.states.${before.status}`)
    if (before.progress === after.progress) return `${label(provider)}: ${from} → ${status}`
    const change = `${label(provider)}: ${before.progress} → ${after.progress}`
    return before.status === after.status ? change : `${change} (${status})`
  }
  let skipped = $state<string[]>([])
  let error = $state('')
  let current = $state(0)
  let confirmed = $state(0)
  let stopped = $state(false)

  onMount(() => {
    void compare()
    return () => controller.abort()
  })

  function checkAccounts() {
    if (lists.some((list) => accounts[list.provider] !== list.accountId))
      throw t('native.tracking.accountChanged')
  }

  async function compare() {
    phase = 'loading'
    error = ''
    stopped = false
    confirmed = current = 0
    rows = []
    skip = []
    skipped = []
    controller = new AbortController()
    const { signal } = controller
    try {
      checkAccounts()
      const [mal, anilist] = await Promise.all([
        accounts.mal ? trackers.mal.snapshot(accounts.mal, signal) : null,
        accounts.anilist ? trackers.anilist.snapshot(accounts.anilist, signal) : null,
      ])
      const plan = await compareLists(local, mal, anilist, async (malIds, page) => {
        const data = await load('browse', { malIds, page }, signal)
        return data.Page
      })
      rows = plan.rows
      skipped = plan.skipped
      phase = 'preview'
    } catch (e) {
      controller.abort()
      error = String(e)
      phase = 'done'
    }
  }

  async function apply() {
    if (phase !== 'preview' || !selected.length) return
    phase = 'saving'
    try {
      for (const row of selected) {
        if (controller.signal.aborted || stopped || !dialogs.element.open) break
        checkAccounts()
        current++
        const { remote, incoming } = changesFor(row, skip)
        let ok = true
        if (row.source !== 'local') {
          const live = await trackers[row.source].activity(row.ids[row.source]!)
          const expected = row.values[row.source]!
          ok = live.status === expected.status && live.progress === expected.progress
        }
        checkAccounts()
        if (controller.signal.aborted || stopped || !dialogs.element.open) break
        if (!localMatches(row, local)) ok = false
        if (ok && incoming.length && row.local) {
          const { title, season, anilist } = row.local
          const key = await invoke<number>('import_progress', {
            title,
            season,
            anilist,
            episodes: incoming.map((m) => [m.id, m.episode]),
          })
          imports.unshift({ key, title, season, count: incoming.length, at: Date.now() })
          imports.splice(20)
        }
        if (ok)
          for (const change of remote) {
            if (controller.signal.aborted || stopped || !dialogs.element.open) {
              ok = false
              break
            }
            checkAccounts()
            const list = trackers[change.provider]
            if (!(await list.merge(accounts[change.provider], change, row.local?.season))) ok = false
          }
        if (ok) confirmed++
        else skipped.push(row.title)
      }
    } catch (e) {
      error = String(e)
    } finally {
      // A response can be lost after a successful write. Always reload on the next visit.
      for (const list of lists) list.refresh()
      await Promise.all(lists.map((list) => list.reloadHistory())).catch((e) => (error = String(e)))
      if (selected.some((r) => r.local)) await library.reload().catch((e) => (error = String(e)))
      phase = 'done'
    }
  }
</script>

{#if phase === 'loading'}
  <p class="working" role="status"><LoaderCircle />{t('dialogs.merge.comparing')}</p>
{:else if phase === 'preview' && rows.length}
  <p class="preview">{t('dialogs.merge.preview')}</p>
  <div class="places">
    {#each places as { source, series, episodes }}
      {#if series}
        <label>
          <input
            type="checkbox"
            class="tick"
            checked={!skip.includes(source)}
            onchange={(e) =>
              (skip = e.currentTarget.checked
                ? skip.filter((s) => s !== source)
                : [...skip, source])}
          />
          <span
            ><strong>{label(source)}</strong><small
              >{source === 'local'
                ? t('dialogs.merge.import', { n: episodes })
                : t('dialogs.merge.update', { n: series })}</small
            ></span
          >
        </label>
      {/if}
    {/each}
    {#if !places.some((p) => p.series)}<p class="tight">{t('dialogs.merge.nothing')}</p>{/if}
  </div>
  <details class="review">
    <summary>{t('dialogs.merge.review', { n: rows.length })}</summary>
    <label class="all">
      <input
        type="checkbox"
        class="tick"
        checked={!!eligible.length && selected.length === eligible.length}
        indeterminate={!!selected.length && selected.length < eligible.length}
        onchange={(e) => {
          for (const row of eligible) row.selected = e.currentTarget.checked
        }}
      />
      {t('dialogs.merge.select')}
      <span class="destination">{t('dialogs.merge.keep')}</span>
    </label>
    <div class="changes">
      {#each rows as row}
        {const changes = $derived(changesFor(row, skip))}
        {const choices = $derived(sources.filter((s) => row.values[s]))}
        <div class="comparison">
          <label>
            <input
              type="checkbox"
              class="tick"
              disabled={!actionable(row)}
              bind:checked={row.selected}
            />
            <span>
              <strong>{row.title}{row.local ? ' / ' + seasonName(row.local.season) : ''}</strong>
              <small>
                {#if changes.incoming.length}<span
                    >Candyplay: {t('dialogs.merge.mark', { n: changes.incoming.length })}</span
                  >{/if}
                {#each changes.remote as change}
                  <span
                    class={change.before && change.before.progress > change.after.progress
                      ? 'lower'
                      : ''}>{describe(change)}</span
                  >
                {/each}
                {#if changes.lower}<span class="lower">{t('dialogs.merge.lower')}</span>{/if}
                {#if !actionable(row)}{t('dialogs.merge.noChange')}{/if}
              </small>
            </span>
          </label>
          {#if choices.length > 1}
            <select
              aria-label={t('dialogs.merge.keep') + ' ' + row.title}
              bind:value={row.source}
              onchange={() => (row.selected = advances(row))}
            >
              {#each choices as source}
                <option value={source}>{label(source)}: {row.values[source]!.progress}</option>
              {/each}
            </select>
          {/if}
        </div>
      {/each}
    </div>
  </details>
{:else if phase === 'preview'}
  <p class="status" role="status">
    {#if !skipped.length}<CircleCheck />{/if}
    {t(skipped.length ? 'dialogs.merge.none' : 'dialogs.merge.equal')}
  </p>
{:else if phase === 'saving'}
  <p class="working" role="status">
    <LoaderCircle />{stopped
      ? t('dialogs.merge.stopping')
      : t('dialogs.merge.saving', { current, total: selected.length })}
  </p>
  <p class="tight">{selected[current - 1]?.title}</p>
  <progress value={current - 1} max={selected.length}></progress>
{:else}
  {#if current}
    <p class={['status', { offline: confirmed < selected.length }]} role="status">
      {#if confirmed === selected.length}<CircleCheck />
      {:else if stopped}{t('dialogs.merge.stopped')}{/if}
      {t('dialogs.merge.result', { n: confirmed, total: selected.length })}
    </p>
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
{/if}

{#if skipped.length && phase !== 'saving'}
  <details>
    <summary>{t('dialogs.merge.skipped', { n: skipped.length })}</summary>
    <p class="tight">{t('dialogs.merge.reason')}</p>
    <ul>
      {#each skipped as title}<li>{title}</li>{/each}
    </ul>
  </details>
{/if}

<div class="actions end">
  {#if phase === 'saving'}
    <button class="btn" disabled={stopped} onclick={() => (stopped = true)}
      >{t('dialogs.merge.stop')}</button
    >
  {:else if phase === 'loading' || (phase === 'preview' && rows.length)}
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    {#if phase === 'preview'}
      <button
        class="btn primary"
        disabled={!selected.length || lists.some((list) => list.busy)}
        onclick={apply}
      >
        {t('dialogs.merge.apply', { n: selected.length })}
      </button>
    {/if}
  {:else}
    {#if current}
      <button class="btn plain" onclick={() => dialogs.show('syncHistory')}
        >{t('dialogs.syncHistory.title')}</button
      >
    {/if}
    {#if error || stopped || (phase === 'done' && confirmed < selected.length)}
      <button class="btn plain" onclick={compare}>{t('dialogs.merge.retry')}</button>
    {/if}
    <button class="btn primary" onclick={dialogs.close}>{t('common.close')}</button>
  {/if}
</div>

<style>
  .working,
  .destination {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .working :global(svg) {
    color: var(--accent);
  }
  @media (prefers-reduced-motion: no-preference) {
    .working :global(svg) {
      animation: spin 1s linear infinite;
    }
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  label {
    margin: 0;
    padding: 0.7rem 0.5rem;
    justify-content: flex-start;
    font-size: 1rem;
    overflow-wrap: anywhere;
  }
  .all {
    color: var(--secondary);
    font-size: 0.94rem;
    border-bottom: 1px solid var(--line);
  }
  .all .destination {
    margin-left: auto;
  }
  input:indeterminate:before {
    clip-path: inset(43% 18%);
    background: var(--fg);
  }
  input.tick:not(:checked):not(:indeterminate)::before {
    visibility: hidden;
  }
  .changes,
  ul {
    max-height: min(39dvh, 24rem);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .changes {
    min-height: 4.5rem;
  }
  .comparison {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    padding: 0.55rem 0;
  }
  .comparison select {
    height: 2.35rem;
    font-size: 0.94rem;
  }
  .comparison label {
    padding-block: 0.35rem;
  }
  .places {
    display: grid;
    gap: 0.25rem;
  }
  .places label,
  .comparison label {
    border-radius: 0.5rem;
  }
  small {
    display: flex;
    flex-wrap: wrap;
    gap: 0.1rem 1rem;
    margin-top: 0.2rem;
    font-size: 0.92rem;
    color: var(--secondary);
  }
  .lower {
    color: var(--alert);
  }
  .comparison + .comparison {
    border-top: 1px solid var(--line);
  }
  label:hover {
    background: var(--control);
  }
  strong {
    font-weight: 600;
  }
  .destination,
  details {
    font-size: 0.92rem;
    color: var(--secondary);
  }
  details {
    min-height: 3rem;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  summary {
    margin: 0.85rem 0 0.5rem;
    cursor: pointer;
  }
  ul {
    max-height: 8rem;
    overflow-wrap: anywhere;
  }
  [role='alert'] {
    color: var(--alert);
  }
  .actions.end {
    margin-top: 1rem;
    padding-top: 1rem;
  }
  @media (max-height: 560px) {
    .preview:has(~ .review[open]),
    .places:has(+ .review[open]) {
      display: none;
    }
    .preview {
      margin-bottom: 0.3rem;
    }
    .actions.end {
      margin-top: 0.55rem;
      padding-top: 0.65rem;
    }
  }
</style>
