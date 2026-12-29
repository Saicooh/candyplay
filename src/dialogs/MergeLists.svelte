<script lang="ts">
  import { onMount } from 'svelte'
  import { ArrowRight, CircleCheck, LoaderCircle } from '@lucide/svelte'
  import { load } from '../discovery/api'
  import { t } from '../lib/i18n'
  import { planMerge, type ListChange } from '../lib/merge'
  import { dialogs } from '../state/dialogs.svelte'
  import { lists, trackers } from '../state/tracking.svelte'

  const accounts = { mal: trackers.mal.accountId!, anilist: trackers.anilist.accountId! }
  let controller: AbortController
  let phase = $state<'loading' | 'preview' | 'saving' | 'done'>('loading')
  let rows = $state<{ change: ListChange; selected: boolean }[]>([])
  let selected = $derived(rows.filter((row) => row.selected))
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
        trackers.mal.snapshot(accounts.mal, signal),
        trackers.anilist.snapshot(accounts.anilist, signal),
      ])
      const plan = await planMerge(mal, anilist, async (malIds, page) => {
        const data = await load('browse', { malIds, page }, signal)
        return data.Page
      })
      rows = plan.changes.map((change) => ({ change, selected: true }))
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
      for (const { change } of selected) {
        if (controller.signal.aborted || stopped || !dialogs.element.open) break
        checkAccounts()
        current++
        const { provider, title } = change
        const list = trackers[provider]
        try {
          if (await list.merge(accounts[provider], change)) confirmed++
          else skipped.push(title)
        } catch (e) {
          if (String(e) === t('native.tracking.missing')) skipped.push(title)
          else throw `${title} · ${list.name} — ${e}`
        }
      }
    } catch (e) {
      error = String(e)
    } finally {
      // A response can be lost after a successful write. Always reload on the next visit.
      for (const list of lists) list.refresh()
      phase = 'done'
    }
  }
</script>

{#snippet progress(value: ListChange['after'])}
  {t(`dialogs.activity.states.${value.status}`)} · {t('artwork.episodes', { n: value.progress })}
{/snippet}

{#if phase === 'loading'}
  <p class="working" role="status"><LoaderCircle />{t('dialogs.merge.comparing')}</p>
{:else if phase === 'preview' && rows.length}
  <p class="preview">{t('dialogs.merge.preview')}</p>
  <label class="all">
    <input
      type="checkbox"
      class="tick"
      checked={selected.length === rows.length}
      indeterminate={!!selected.length && selected.length < rows.length}
      onchange={(e) => {
        for (const row of rows) row.selected = e.currentTarget.checked
      }}
    />
    {t('dialogs.merge.select')}
    <span class="destination">{t('dialogs.merge.destination')}</span>
  </label>
  <div class="changes">
    {#each rows as { change }, i}
      <label>
        <input type="checkbox" class="tick" bind:checked={rows[i].selected} />
        <span class="grow">
          <strong>{change.title}</strong>
          <span class="difference">
            {#if change.before}
              <span>{@render progress(change.before)}</span>
            {:else}
              <span>{t('dialogs.activity.unlisted')}</span>
            {/if}
            <ArrowRight size={15} />
            <b>{@render progress(change.after)}</b>
          </span>
        </span>
        <span class="destination">
          <img src={change.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
          {trackers[change.provider].name}
        </span>
      </label>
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
  <p class="tight">{selected[current - 1]?.change.title}</p>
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
  .changes,
  ul {
    max-height: min(39dvh, 24rem);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .changes {
    min-height: 4.5rem;
  }
  .changes label + label {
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
  img {
    width: 1.6rem;
    border-radius: 0.35rem;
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
