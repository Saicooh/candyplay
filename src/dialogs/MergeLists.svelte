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
    type Comparison,
    type Source,
  } from '../lib/compare'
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
  const actionable = (row: Comparison) => {
    const { remote, incoming } = changesFor(row)
    return !!(remote.length || incoming.length)
  }
  let eligible = $derived(rows.filter(actionable))
  let selected = $derived(eligible.filter((row) => row.selected))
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
        const { remote, incoming } = changesFor(row)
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
      {const changes = $derived(changesFor(row))}
      <div class="comparison">
        <label>
          <input type="checkbox" class="tick" disabled={!actionable(row)} bind:checked={row.selected} />
          <strong>{row.title}{row.local ? ' / ' + seasonName(row.local.season) : ''}</strong>
        </label>
        <select
          aria-label={t('dialogs.merge.keep') + ' ' + row.title}
          bind:value={row.source}
          onchange={() => {
            row.selected = false
            row.importOnly = false
          }}
        >
          {#each sources as source}
            {#if row.values[source]}<option value={source}>{label(source)}</option>{/if}
          {/each}
        </select>
        <div class="difference">
          {#each sources as source}
            {const value = $derived(row.values[source])}
            {#if value || (source !== 'local' && row.ids[source])}
              <span
                >{label(source)} <b>{value ? value.progress : '—'}</b>{value && source !== 'local'
                  ? ' (' + t(`dialogs.activity.states.${value.status}`) + ')'
                  : ''}</span
              >
            {/if}
          {/each}
        </div>
        <div class="difference">
          {#if changes.incoming.length}<b>{t('dialogs.merge.import', { n: changes.incoming.length })}</b
            >{/if}
          {#each changes.remote as change}
            <b class={change.before && change.before.progress > change.after.progress ? 'lower' : ''}
              >{label(change.provider)} → {change.after.progress} ({t(
                `dialogs.activity.states.${change.after.status}`,
              )})</b
            >
          {/each}
          {#if changes.lower}<span class="warning">{t('dialogs.merge.lower')}</span>{/if}
          {#if !actionable(row)}{t('dialogs.merge.noChange')}{/if}
        </div>
        {#if changes.incoming.length && (changes.remote.length || row.importOnly)}
          <label class="import-only">
            <input
              type="checkbox"
              class="tick"
              bind:checked={row.importOnly}
              onchange={() => (row.selected = false)}
            />
            {t('dialogs.merge.importOnly')}
          </label>
        {/if}
      </div>
    {/each}
  </div>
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
  .destination,
  .difference {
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
  .comparison .import-only {
    grid-column: 1/-1;
    font-size: 0.92rem;
    color: var(--secondary);
  }
  .comparison .difference {
    grid-column: 1/-1;
    padding-left: 0.45rem;
    column-gap: 1rem;
  }
  .difference b.lower,
  .warning {
    color: var(--alert);
  }
  .comparison + .comparison {
    border-top: 1px solid var(--line);
  }
  label:hover {
    background: var(--control);
  }
  strong,
  b {
    font-weight: 600;
  }
  .difference,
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
  .difference {
    margin-top: 0.25rem;
    gap: 0.15rem 0.45rem;
    flex-wrap: wrap;
  }
  .difference b {
    color: var(--info);
  }
  .destination {
    min-width: 8rem;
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
    .preview {
      margin-bottom: 0.3rem;
    }
    .actions.end {
      margin-top: 0.55rem;
      padding-top: 0.65rem;
    }
  }
</style>
