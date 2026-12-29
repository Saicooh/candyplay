<script lang="ts">
  import { untrack } from 'svelte'
  import { Check, RefreshCw, X } from '@lucide/svelte'
  import { states, type Activity, type Lookup, type WatchState } from '../lib/activity'
  import { t } from '../lib/i18n'
  import type { ListSync } from '../state/tracking.svelte'

  let { list, id, lookup }: { list: ListSync; id?: number | null; lookup: Lookup } = $props()
  let current = $state.raw<Activity>()
  let selected = $state<WatchState | null>(null)
  let busy = $state(false)
  let saved = $state(false)
  let error = $state('')
  let changed = $derived(current && selected && current.status !== selected)
  let locked = $derived(busy || !!list.busy)
  let stale = true

  async function request(save = false) {
    if (!id || busy || list.busy) return
    const change = save && current && selected ? { before: current, status: selected } : undefined
    // A sync can refresh the entry before the user saves their choice.
    const choice = changed && !change ? selected : null
    stale = false
    busy = true
    error = ''
    saved = false
    try {
      current = await list.activity(id, change)
      selected = choice ?? current.status
      saved = !!change
    } catch (e) {
      // A failed response may follow a successful write. Retry by reading the list.
      current = undefined
      selected = null
      error = String(e)
    } finally {
      busy = false
    }
  }

  // Read the entry on opening and after each sync. An error stays until the user retries.
  $effect(() => {
    if (list.busy) stale = true
    else if (stale && !busy && !error) untrack(() => void request())
  })
</script>

<div class="entry" role="group" aria-label={list.name}>
  <div class="identity">
    <img src={list.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
    <div>
      <strong>{list.name}</strong>
      <small title={list.user ?? ''}>{list.user}</small>
    </div>
  </div>
  {#if id ? !current && !error && locked : lookup.busy}
    <span role="status">{t('dialogs.activity.loading')}</span>
  {:else if id ? error : lookup.error}
    <span class="error" role="alert">{id ? error : lookup.error}</span>
    <button class="retry" disabled={!!id && locked} onclick={() => (id ? request() : lookup.retry())}
      ><RefreshCw size={15} />{t('actions.retry')}</button
    >
  {:else if !id}
    <span>{t('dialogs.activity.missing')}</span>
  {:else if current}
    <span class="count" role="status">
      {#if saved && !changed}
        <span class="done"><Check size={15} />{t('settings.footer.saved')}</span>
      {/if}
      {#if current.status}
        {current.total
          ? t('dialogs.activity.count', { watched: current.progress, total: current.total })
          : t('artwork.episodes', { n: current.progress })}
      {/if}
    </span>
    <div class="edit">
      <select
        aria-label={t('dialogs.activity.label', { service: list.name })}
        bind:value={selected}
        disabled={locked}
        onchange={() => (saved = false)}
      >
        {#if !current.status}<option value={null} disabled>{t('dialogs.activity.unlisted')}</option>{/if}
        {#each states as status}<option value={status}>{t(`dialogs.activity.states.${status}`)}</option
          >{/each}
      </select>
      {#if changed}
        <button class="btn primary" disabled={locked} onclick={() => request(true)}>
          {t(busy ? 'settings.footer.saving' : 'common.save')}
        </button>
        <button
          class="icon"
          disabled={locked}
          aria-label={t('common.cancel')}
          title={t('common.cancel')}
          onclick={() => (selected = current?.status ?? null)}><X size={17} /></button
        >
      {:else}
        <button
          class="icon"
          disabled={locked}
          aria-label={t('dialogs.activity.refresh')}
          title={t('dialogs.activity.refresh')}
          onclick={() => request()}><RefreshCw size={15} /></button
        >
      {/if}
    </div>
  {/if}
</div>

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
  .count {
    text-align: right;
    font-variant-numeric: tabular-nums;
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
</style>
