<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { Check, ChevronDown, RefreshCw, Star, Undo2 } from '@lucide/svelte'
  import {
    editActivity,
    sameEntry,
    states,
    type Activity,
    type Lookup,
    type WatchState,
  } from '../lib/activity'
  import { maximum } from '../lib/lists'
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
  let start = $state('')
  let finish = $state('')
  let repeat = $state(0)
  let notes = $state('')
  let expanded = $state(false)
  let busy = $state(false)
  let saved = $state(false)
  let confirming = $state(untrack(() => review === 'undo'))
  let error = $state('')
  let draft = $derived(
    current && selected && progress !== undefined
      ? editActivity(current, selected, progress, score ?? 0, { start, finish, notes, repeat })
      : undefined,
  )
  let changed = $derived(
    !!current &&
      (progress === undefined ||
        (!!draft && (draft.status !== draft.before.status || Object.keys(draft.fields).length > 0))),
  )
  const completeDate = (value: string) => /^\d{4}-(?!00)\d{2}-(?!00)\d{2}$/.test(value)
  let invalid = $derived(completeDate(start) && completeDate(finish) && start > finish)
  let locked = $derived(busy || !!list.busy)
  let receipt = $derived(list.recent.find((r) => r.after.mediaId === id))
  let canUndo = $derived(receipt && current?.revision && sameEntry(receipt.after, current))
  let before = $derived(receipt?.before)
  let format = $derived(current?.details.format ?? 'POINT_10')
  let scale = $derived({ max: maximum(format), step: format === 'POINT_10_DECIMAL' ? 0.1 : 1 })
  let options = $derived(Array.from({ length: scale.max }, (_, i) => scale.max - i))
  let stale = true
  const countId = $props.id()
  let entry: HTMLDivElement

  function reset() {
    selected = current?.status ?? null
    progress = current?.progress
    if (!current) return
    score = current.details.score || undefined
    ;({ start, finish, notes, repeat } = current.details)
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
    if (value === undefined || !Number.isInteger(value) || value < 0) return
    if (value && value === current?.total) selected = 'finished'
    else if (selected === 'finished' || (value && selected !== 'rewatching')) selected = 'watching'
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
        if (!draft || !changed || invalid) return
        current = await list.activity(id, draft)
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
        <div class="counter">
          <label for={countId}>{t('dialogs.activity.watched')}</label>
          <span class="number">
            <input
              id={countId}
              required
              type="number"
              min="0"
              max={current.total ?? 2147483647}
              step="1"
              disabled={locked}
              bind:value={() => progress, setProgress}
            />
            {#if current.total}<span>/ {current.total}</span>{/if}
            <button
              type="button"
              class="increment"
              disabled={locked ||
                selected === 'finished' ||
                progress === undefined ||
                !Number.isInteger(progress) ||
                progress < 0 ||
                progress >= (current.total ?? 2147483647)}
              aria-label={t('lists.advance', { service: list.name })}
              onclick={() => setProgress((progress ?? 0) + 1)}>+1</button
            >
          </span>
        </div>
        <label class="rating">
          <span
            ><Star size={14} fill={score ? 'currentColor' : 'none'} />{t('dialogs.activity.score')}</span
          >
          {#if scale.max <= 10 && scale.step === 1}
            <select disabled={locked || !selected} bind:value={score}>
              <option value={undefined}>{t('lists.unset')}</option>
              {#each options as value}
                <option {value}
                  >{format === 'POINT_3'
                    ? t(value === 3 ? 'lists.good' : value === 2 ? 'lists.ok' : 'lists.bad')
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
                placeholder={t('lists.unset')}
                disabled={locked || !selected}
                bind:value={score}
              />
              <span>/ {scale.max}</span>
            </span>
          {/if}
        </label>
      </div>
      {#if selected}
        <button
          class="more"
          type="button"
          aria-expanded={expanded}
          onclick={() => (expanded = !expanded)}>{t('lists.more')}<ChevronDown size={15} /></button
        >
      {/if}
      {#if selected && expanded}
        <fieldset class="entry-details" disabled={locked}>
          <label
            >{t('lists.start')}<input
              type="date"
              required={completeDate(current.details.start)}
              bind:value={start}
              max={completeDate(finish) ? finish : '9999-12-31'}
            /></label
          >
          <label
            >{t('lists.finish')}<input
              type="date"
              required={completeDate(current.details.finish)}
              bind:value={finish}
              min={completeDate(start) ? start : undefined}
              max="9999-12-31"
            /></label
          >
          <label
            >{t('lists.repeat')}<input
              type="number"
              required
              min="0"
              max="9999"
              bind:value={repeat}
            /></label
          >
          <label class="notes"
            >{t('lists.notes')}<textarea rows="2" maxlength="10000" bind:value={notes}></textarea></label
          >
          {#if invalid}<span role="alert">{t('lists.dateError')}</span>{/if}
        </fieldset>
      {/if}
      {#if changed}
        <div class="actions">
          <button type="button" class="btn plain" disabled={locked} onclick={reset}
            >{t('common.cancel')}</button
          >
          <button class="btn primary" type="submit" disabled={locked || invalid || !draft}>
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
  .counter,
  label {
    display: grid;
    gap: 0.4rem;
    justify-content: stretch;
    min-width: 0;
    min-height: 0;
    margin: 0;
  }
  .fields > label,
  .counter {
    grid-template-rows: 1.3rem 2.5rem;
    align-items: center;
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
    min-width: 0;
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
  .increment {
    padding: 0.25rem 0;
    color: var(--accent);
    font-weight: 600;
  }
  .more {
    justify-self: start;
    display: flex;
    align-items: center;
    gap: 0.32rem;
    color: var(--secondary);
    font-size: 0.92rem;
  }
  .more:hover {
    color: var(--accent);
  }
  .more[aria-expanded='true'] :global(svg) {
    transform: rotate(180deg);
  }
  .more,
  .entry-details {
    grid-column: 1 / -1;
  }
  .entry-details {
    width: 100%;
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    min-width: 0;
  }
  .entry-details input {
    width: 100%;
    text-align: left;
    height: 2.5rem;
    padding-inline: 0.65rem;
    cursor: text;
  }
  .entry-details label {
    flex: 1 1 10rem;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-content: stretch;
    min-width: 0;
  }
  .entry-details label:nth-child(3) {
    flex-basis: 7rem;
  }
  .entry-details .notes {
    flex-basis: 100%;
  }
  textarea {
    width: 100%;
    resize: vertical;
    min-height: 4rem;
    padding: 0.65rem;
    font: inherit;
    background: var(--control);
    color: var(--fg);
    border: 1px solid var(--line);
    border-radius: 0.55rem;
  }
  [role='alert'] {
    color: var(--alert);
  }
  @container (max-width: 31rem) {
    .fields {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .fields > label:first-child {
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
