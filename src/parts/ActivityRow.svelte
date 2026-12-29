<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { Check, RefreshCw, Star, Undo2 } from '@lucide/svelte'
  import {
    editActivity,
    sameEntry,
    scales,
    states,
    type Activity,
    type Lookup,
    type WatchState,
  } from '../lib/activity'
  import { t } from '../lib/i18n'
  import type { ListSync } from '../state/tracking.svelte'

  let {
    list,
    id,
    lookup,
    review,
  }: {
    list: ListSync
    id?: number | null
    lookup: Lookup
    review?: 'undo' | 'score'
  } = $props()
  let current = $state.raw<Activity>()
  let selected = $state<WatchState | null>(null)
  let progress = $state<number>()
  let score = $state<number>()
  let busy = $state(false)
  let saved = $state(false)
  let confirming = $state(untrack(() => review === 'undo'))
  let error = $state('')
  let changed = $derived(
    current &&
      selected &&
      (current.status !== selected || progress !== current.progress || (score ?? 0) !== current.score),
  )
  let locked = $derived(busy || !!list.busy)
  let receipt = $derived(list.recent.find((r) => r.after.mediaId === id))
  let canUndo = $derived(receipt && current && sameEntry(receipt.after, current))
  let before = $derived(receipt?.before)
  let scale = $derived(scales[current?.scale ?? 'POINT_10'])
  let options = $derived(Array.from({ length: scale.max }, (_, i) => scale.max - i))
  let stale = true
  let entry: HTMLDivElement

  function reset() {
    selected = current?.status ?? null
    progress = current?.progress
    score = current?.score || undefined
    saved = false
  }

  function setStatus(value: WatchState | null) {
    const previous = selected
    selected = value
    if (selected === 'finished' && current?.total) progress = current.total
    else if (previous === 'finished' && current?.status !== 'finished') progress = current?.progress
  }

  function setProgress(value: number | undefined) {
    progress = value
    if (selected === 'finished' && value !== undefined && current?.total && value < current.total)
      selected = 'watching'
  }

  async function request(action: 'read' | 'save' | 'undo' = 'read') {
    if (!id || locked) return
    stale = false
    busy = true
    error = ''
    saved = false
    try {
      if (action === 'undo') {
        if (!receipt || !canUndo) return
        current = await list.undo(receipt.key)
      } else if (action === 'save') {
        if (!current || !selected || progress === undefined || !changed) return
        current = await list.activity(id, editActivity(current, selected, progress, score ?? 0))
      } else {
        current = await list.activity(id)
      }
      reset()
      if (action !== 'read') {
        confirming = false
        saved = true
      }
    } catch (e) {
      // A failed response may follow a successful write. Retry by reading the list.
      current = undefined
      error = String(e)
    } finally {
      busy = false
    }
    if (review === 'score' && action === 'read' && current?.status === 'finished' && !score) {
      await tick()
      if (document.activeElement?.matches('.dialog-title .icon'))
        entry?.querySelector<HTMLElement>('.rating input, .rating select')?.focus()
    }
  }

  // Keep a draft anchored to the version it was edited against. The service rechecks it on save.
  $effect(() => {
    if (list.busy) stale = true
    else if (stale && !busy && !error && !changed) untrack(() => void request())
  })
</script>

<div class="entry" bind:this={entry} role="group" aria-label={list.name}>
  <div class="account">
    <img src={list.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
    <div class="identity">
      <strong>{list.name}</strong>
      <small title={list.user ?? ''}>{list.user}</small>
    </div>
    {#if current}
      {#if saved && !changed}
        <span class="done" role="status"><Check size={15} />{t('settings.footer.saved')}</span>
      {/if}
      {#if !changed && !(canUndo && confirming)}
        {#if canUndo}
          <button class="undo" disabled={locked} onclick={() => (confirming = true)}>
            <Undo2 size={16} />{t('tracking.undo')}
          </button>
        {/if}
        <button
          class="icon"
          disabled={locked}
          aria-label={t('dialogs.activity.refresh')}
          title={t('dialogs.activity.refresh')}
          onclick={() => request()}><RefreshCw size={16} /></button
        >
      {/if}
    {/if}
  </div>
  {#if id ? !current && !error && locked : lookup.busy}
    <small role="status">{t('dialogs.activity.loading')}</small>
  {:else if id ? error : lookup.error}
    <div class="actions">
      <small class="error" role="alert">{id ? error : lookup.error}</small>
      <button class="retry" disabled={!!id && locked} onclick={() => (id ? request() : lookup.retry())}
        ><RefreshCw size={15} />{t('actions.retry')}</button
      >
    </div>
  {:else if !id}
    <small>{t('dialogs.activity.missing')}</small>
  {:else if current && canUndo && confirming && before}
    <div class="restore">
      <span
        >{before.status
          ? t('tracking.restore', {
              from: current.progress,
              to: before.progress,
              status: t(`dialogs.activity.states.${before.status}`),
            })
          : t('tracking.removeNew', { service: list.name })}</span
      >
      <div class="actions">
        <button class="btn plain" disabled={locked} onclick={() => (confirming = false)}
          >{t('common.cancel')}</button
        >
        <button class="btn primary" disabled={locked} onclick={() => request('undo')}>
          {t(busy ? 'settings.footer.saving' : before.status ? 'tracking.undo' : 'tracking.remove')}
        </button>
      </div>
    </div>
  {:else if current}
    <form
      onsubmit={(e) => {
        e.preventDefault()
        void request('save')
      }}
    >
      <div class="fields">
        <label>
          {t('dialogs.activity.status')}
          <select
            aria-label={t('dialogs.activity.label', { service: list.name })}
            bind:value={() => selected, setStatus}
            disabled={locked}
          >
            {#if !current.status}<option value={null} disabled>{t('dialogs.activity.unlisted')}</option
              >{/if}
            {#each states as status}<option value={status}
                >{t(`dialogs.activity.states.${status}`)}</option
              >{/each}
          </select>
        </label>
        <label>
          {t('dialogs.activity.watched')}
          <span class="number">
            <input
              required
              type="number"
              min="0"
              max={current.total ?? 2147483647}
              step="1"
              disabled={locked || !selected}
              bind:value={() => progress, setProgress}
            />
            {#if current.total}<span>/ {current.total}</span>{/if}
          </span>
        </label>
        <label class="rating">
          <span
            ><Star size={14} fill={score ? 'currentColor' : 'none'} />{t('dialogs.activity.score')}</span
          >
          {#if scale.max <= 10 && scale.step === 1}
            <select disabled={locked || !selected} bind:value={score}>
              <option value={undefined}>{t('dialogs.activity.unrated')}</option>
              {#each options as value}
                <option {value}
                  >{current.scale === 'POINT_3'
                    ? t(
                        value === 3
                          ? 'dialogs.activity.liked'
                          : value === 2
                            ? 'dialogs.activity.neutral'
                            : 'dialogs.activity.disliked',
                      )
                    : `${value} / ${scale.max}`}</option
                >
              {/each}
            </select>
          {:else}
            <span class="number">
              <input
                type="number"
                min="0"
                max={scale.max}
                step={scale.step}
                placeholder={t('dialogs.activity.unrated')}
                disabled={locked || !selected}
                bind:value={score}
              />
              <span>/ {scale.max}</span>
            </span>
          {/if}
        </label>
      </div>
      {#if changed}
        <div class="actions">
          <button type="button" class="btn plain" disabled={locked} onclick={reset}
            >{t('common.cancel')}</button
          >
          <button class="btn primary" type="submit" disabled={locked}>
            {t(busy ? 'settings.footer.saving' : 'common.save')}
          </button>
        </div>
      {:else if confirming && !canUndo}
        <small role="status">{t('native.tracking.changed')}</small>
      {/if}
    </form>
  {/if}
</div>

<style>
  .entry {
    display: grid;
    gap: 0.9rem;
    padding: 1rem 1.1rem;
    border: 1px solid var(--line);
    border-radius: 0.78rem;
    min-width: 0;
    container-type: inline-size;
  }
  .entry:has(form .actions) {
    grid-template-columns: minmax(0, 1fr) auto;
  }
  form {
    display: contents;
  }
  form .actions {
    grid-area: 1 / 2;
  }
  .account,
  .done,
  .number,
  .rating > span {
    display: flex;
    align-items: center;
    gap: 0.45rem;
  }
  .account {
    gap: 0.75rem;
    min-height: 2.52rem;
    min-width: 0;
  }
  .account img {
    width: 2.2rem;
    height: 2.2rem;
    border-radius: 0.5rem;
  }
  .identity {
    flex: 1;
    min-width: 0;
  }
  small,
  label,
  .undo,
  .done {
    color: var(--secondary);
    font-size: 0.92rem;
  }
  small {
    display: block;
  }
  .identity small,
  .identity strong {
    display: block;
    text-overflow: ellipsis;
    overflow: hidden;
    white-space: nowrap;
  }
  .identity small {
    margin-top: 0.1rem;
  }
  .error {
    color: var(--alert);
    overflow-wrap: anywhere;
  }
  .retry,
  .undo:hover {
    color: var(--accent);
  }
  .done {
    color: var(--info);
  }
  .fields {
    grid-column: 1 / -1;
    display: grid;
    gap: 0.85rem;
    grid-template-columns: 1.2fr 1fr 1fr;
    font-variant-numeric: tabular-nums;
  }
  label {
    display: grid;
    gap: 0.4rem;
    justify-content: stretch;
    min-width: 0;
    margin: 0;
  }
  .number,
  select {
    height: 2.5rem;
    width: 100%;
    font-size: 0.96rem;
    padding-inline: 0.65rem;
  }
  .number {
    background: var(--control);
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    min-width: 0;
    white-space: nowrap;
  }
  .number:focus-within {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }
  .number input {
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
    outline: none;
    background: transparent;
    cursor: text;
  }
  .number input:invalid {
    color: var(--alert);
  }
  .number input:disabled,
  select:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .number input::placeholder {
    color: var(--muted);
  }
  .rating > span:first-child :global(svg) {
    color: var(--accent);
  }
  .actions {
    justify-content: flex-end;
    gap: 0.5rem;
    flex-wrap: wrap;
  }
  .restore .actions {
    margin-top: 0.8rem;
  }
  .btn {
    font-size: 0.94rem;
    min-height: 2.35rem;
    padding-inline: 0.95rem;
  }
  .restore {
    line-height: 1.5;
    color: var(--secondary);
  }
  @container (max-width: 31rem) {
    .fields {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .fields label:first-child {
      grid-column: 1/-1;
    }
  }
  @media (max-height: 560px) {
    .entry {
      gap: 0.6rem;
      padding-block: 0.7rem;
    }
  }
</style>
