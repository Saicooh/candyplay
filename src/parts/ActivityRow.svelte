<script lang="ts">
  import { untrack } from 'svelte'
  import { Check, ChevronDown, RefreshCw, Star, X } from '@lucide/svelte'
  import { states, type Activity, type Lookup, type WatchState, type Fields } from '../lib/activity'
  import { maximum } from '../lib/lists'
  import { t } from '../lib/i18n'
  import type { ListSync } from '../state/tracking.svelte'

  let { list, id, lookup }: { list: ListSync; id?: number | null; lookup: Lookup } = $props()
  let current = $state.raw<Activity>()
  let status = $state<WatchState | null>(null)
  let progress = $state(0)
  let score = $state(0)
  let start = $state('')
  let finish = $state('')
  let repeat = $state(0)
  let notes = $state('')
  let expanded = $state(false)
  let busy = $state(false)
  let saved = $state(false)
  let error = $state('')
  let stale = true
  let locked = $derived(busy || !!list.busy)
  let scale = $derived(current?.details.format ?? 'POINT_10')
  let max = $derived(maximum(scale))
  let fields = $derived.by(() => {
    const data: Fields = {}
    if (!current) return data
    const prev = current.details
    if (progress !== current.progress) data.progress = progress
    if (score !== prev.score) data.score = score
    if (start && start !== prev.start) data.start = start
    if (finish && finish !== prev.finish) data.finish = finish
    if (repeat !== prev.repeat) data.repeat = repeat
    if (notes !== prev.notes) data.notes = notes
    return data
  })
  let changed = $derived(
    !!current && !!status && (status !== current.status || Object.keys(fields).length > 0),
  )
  const completeDate = (value: string) => /^\d{4}-(?!00)\d{2}-(?!00)\d{2}$/.test(value)
  let invalid = $derived(completeDate(start) && completeDate(finish) && start > finish)
  function reset() {
    if (!current) return
    status = current.status
    progress = current.progress
    ;({ score, start, finish, repeat, notes } = current.details)
    saved = false
  }
  function advance(n: number) {
    progress = n
    if (!Number.isInteger(n) || n < 0) return
    if (n === 0) {
      if (status === 'finished') status = 'watching'
      return
    }
    if (current?.total === n) status = 'finished'
    else if (status !== 'rewatching') status = 'watching'
  }
  function choose(value: WatchState) {
    if (value === 'finished' && current?.total) progress = current.total
    else if (status === 'finished' && current && current.status !== 'finished')
      progress = current.progress
    status = value
  }
  async function request(save = false) {
    if (!id || locked) return
    const change = save && changed && status && current ? { before: current, status, fields } : undefined
    stale = false
    busy = true
    error = ''
    saved = false
    try {
      current = await list.activity(id, change)
      reset()
      saved = !!change
    } catch (e) {
      // A failed response can follow a successful write. Always re-read before retrying.
      current = undefined
      error = String(e)
    } finally {
      busy = false
    }
  }
  $effect(() => {
    if (list.busy) stale = true
    else if (stale && !busy && !error && !changed) untrack(() => void request())
  })
</script>

<form
  class="entry"
  aria-label={list.name}
  onsubmit={(e) => {
    e.preventDefault()
    if (changed && !invalid) void request(true)
  }}
>
  <div class="identity">
    <img src={list.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
    <div><strong>{list.name}</strong><small>{list.user}</small></div>
  </div>
  {#if id ? !current && !error && locked : lookup.busy}
    <span role="status">{t('dialogs.activity.loading')}</span>
  {:else if id ? error : lookup.error}
    <span class="error" role="alert">{id ? error : lookup.error}</span>
    <button
      type="button"
      class="retry"
      disabled={!!id && locked}
      onclick={() => (id ? request() : lookup.retry())}
      ><RefreshCw size={15} />{t('actions.retry')}</button
    >
  {:else if !id}
    <span>{t('dialogs.activity.missing')}</span>
  {:else if current}
    {#if saved && !changed}<span class="done" role="status"
        ><Check size={15} />{t('settings.footer.saved')}</span
      >{/if}
    <div class="edit">
      <select
        aria-label={t('dialogs.activity.label', { service: list.name })}
        value={status ?? ''}
        disabled={locked}
        onchange={(e) => choose(e.currentTarget.value as WatchState)}
      >
        {#if !current.status}<option value="" disabled>{t('dialogs.activity.unlisted')}</option>{/if}
        {#each states as state}<option value={state}>{t(`dialogs.activity.states.${state}`)}</option
          >{/each}
      </select>
      {#if changed}
        <button type="submit" class="btn primary" disabled={locked || invalid}
          >{t(busy ? 'settings.footer.saving' : 'common.save')}</button
        >
        <button
          type="button"
          class="icon"
          disabled={locked}
          aria-label={t('common.cancel')}
          onclick={reset}><X size={17} /></button
        >
      {:else}
        <button
          type="button"
          class="icon"
          disabled={locked}
          aria-label={t('dialogs.activity.refresh')}
          title={t('dialogs.activity.refresh')}
          onclick={() => request()}><RefreshCw size={15} /></button
        >
      {/if}
    </div>
    <fieldset class="values" disabled={locked}>
      <div class="counter">
        <label
          >{t('lists.watched')}
          <input
            aria-label={current.total
              ? t('dialogs.activity.count', { watched: progress, total: current.total })
              : t('lists.watched')}
            type="number"
            min="0"
            max={current.total ?? 2147483647}
            step="1"
            required
            value={progress}
            oninput={(e) => advance(e.currentTarget.valueAsNumber)}
          />
          {#if current.total}<span>/ {current.total}</span>{/if}
        </label>
        <button
          type="button"
          class="btn"
          disabled={status === 'finished' ||
            !Number.isInteger(progress) ||
            progress < 0 ||
            progress >= (current.total ?? 2147483647)}
          aria-label={t('lists.advance', { service: list.name })}
          onclick={() => advance(progress + 1)}>+1</button
        >
      </div>
      {#if status}
        <label class={['score', { prompt: status === 'finished' && !score }]}>
          <Star size={16} fill={score ? 'currentColor' : 'none'} />{t('lists.score')}
          {#if max === 3}
            <select bind:value={score}>
              {#each ['unset', 'bad', 'ok', 'good'] as choice, n}
                <option value={n}>{t(`lists.${choice as 'unset' | 'bad' | 'ok' | 'good'}`)}</option>
              {/each}
            </select>
          {:else}
            <input
              type="number"
              min="0"
              {max}
              step={scale === 'POINT_10_DECIMAL' ? 0.1 : 1}
              placeholder="–"
              value={score || ''}
              oninput={(e) => (score = e.currentTarget.valueAsNumber || 0)}
            />
            <span>/ {max}</span>
          {/if}
        </label>
        <button
          class="more"
          type="button"
          aria-expanded={expanded}
          onclick={() => (expanded = !expanded)}>{t('lists.more')}<ChevronDown size={15} /></button
        >
      {/if}
    </fieldset>
    {#if status && expanded}
      <fieldset class="extra" disabled={locked}>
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
  {/if}
</form>

<style>
  .entry,
  .identity,
  .edit,
  .done {
    display: flex;
    align-items: center;
  }
  .entry {
    flex-wrap: wrap;
    border: 1px solid var(--line);
    border-radius: 0.78rem;
    padding: 0.83rem 0.9rem;
    gap: 0.8rem;
    min-width: 0;
  }
  .identity {
    gap: 0.72rem;
    flex: 1 1 10rem;
    min-width: 0;
  }
  .identity div {
    min-width: 0;
  }
  .identity img {
    width: 2.15rem;
    height: 2.15rem;
    border-radius: 0.5rem;
  }
  small,
  .entry > span {
    font-size: 0.9rem;
    color: var(--secondary);
  }
  small {
    display: block;
    text-overflow: ellipsis;
    white-space: nowrap;
    overflow: hidden;
    margin-top: 0.16rem;
  }
  .entry > span.error {
    flex: 2 1 12rem;
    overflow-wrap: anywhere;
    color: var(--alert);
  }
  .retry {
    color: var(--accent);
  }

  .done {
    gap: 0.32rem;
    color: var(--info);
    justify-content: end;
  }
  .edit {
    gap: 0.45rem;
    margin-left: auto;
    max-width: 100%;
  }
  select {
    width: 11rem;
  }
  select,
  .btn {
    font-size: 0.94rem;
    min-height: 2.35rem;
    height: 2.35rem;
    padding-inline: 0.75rem;
  }
  .icon {
    width: 1.9rem;
    height: 2.35rem;
    flex: none;
    color: var(--secondary);
  }
  .icon:hover {
    color: var(--accent);
  }

  .edit {
    flex-wrap: wrap;
  }
  .values,
  .extra {
    width: 100%;
    display: flex;
    gap: 0.7rem 1.1rem;
    flex-wrap: wrap;
    align-items: center;
    font-size: 0.94rem;
  }
  label,
  .counter,
  .more {
    display: flex;
    align-items: center;
    gap: 0.42rem;
    color: var(--secondary);
  }
  .entry label {
    margin: 0;
    min-height: 0;
  }
  .more {
    margin-left: auto;
  }
  .more[aria-expanded='true'] :global(svg) {
    transform: rotate(180deg);
  }
  .counter .btn {
    padding: 0 0.64rem;
    color: var(--accent);
  }
  input {
    width: 4.55rem;
    height: 2.35rem;
    padding-inline: 0.45rem;
    cursor: text;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .score input {
    width: 4rem;
  }
  .score select {
    width: 8rem;
  }
  .prompt,
  .more:hover {
    color: var(--accent);
  }
  .extra label {
    flex: 1 1 10rem;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-content: stretch;
    min-width: 0;
  }
  .extra input {
    width: 100%;
    text-align: left;
  }
  .extra label:nth-child(3) {
    flex-basis: 7rem;
  }
  .extra .notes {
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
  @media (max-width: 700px) {
    .edit {
      margin-left: 0;
    }
    .more {
      margin-left: 0;
    }
  }
</style>
