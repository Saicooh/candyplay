<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { Check, ExternalLink, RefreshCw, ScanSearch } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { place } from '../lib/format'
  import { identity } from '../lib/artwork'
  import type { ListSync } from '../state/tracking.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'

  let { list }: { list: ListSync } = $props()
  let confirming = $state(false)
  let connecting = $derived(list.busy === 'connect')
  let jobs = $derived(
    list.pending.map((job) => ({
      job,
      m: library.own.items.find(
        (item) => !item.unsure && item.episode === job.episode && identity(item) === identity(job),
      ),
    })),
  )
  function disconnect() {
    if (list.pending.length && !confirming) {
      confirming = true
      return
    }
    confirming = false
    void list.run('disconnect')
  }
</script>

<div class="list">
  {#if list.user || connecting || !list.configured}
    <div class="heading">
      <h3>{list.name}</h3>
      {#if list.user}<span><Check size={16} />{list.user}</span>{/if}
    </div>
  {/if}
  {#if connecting}
    <div class="actions">
      <small role="status">{t('tracking.wait')}</small>
      <button
        class="btn outline"
        onclick={() => invoke('tracking_cancel', { provider: list.provider }).catch(notices.fail)}
      >
        {t('common.cancel')}
      </button>
    </div>
  {:else if list.user}
    <div class="actions">
      {#if confirming}
        <small>{t('tracking.confirm')}</small>
        <button onclick={() => (confirming = false)}>{t('common.cancel')}</button>
      {:else if list.pending.length}
        <button class="btn outline" disabled={!!list.busy} onclick={() => list.sync()}>
          <RefreshCw size={16} />{t('tracking.retry')}
        </button>
        <button disabled={!!list.busy} onclick={() => list.run('connect')}>{t('tracking.renew')}</button>
      {/if}
      <button disabled={!!list.busy} onclick={disconnect}>{t('tracking.disconnect')}</button>
    </div>
  {:else if list.configured}
    <div class="actions">
      <button class="btn outline" disabled={!!list.busy} onclick={() => list.run('connect')}>
        <ExternalLink size={16} />{t('tracking.connect', { service: list.name })}
      </button>
    </div>
  {:else if !list.busy && !list.issue}
    <small>{t('native.tracking.unavailable', { service: list.name })}</small>
  {/if}
  <div role="status">
    {#if list.busy === 'sync'}<small>{t('tracking.syncing')}</small>
    {:else if list.issue}<small class="error">{list.issue}</small>{/if}
  </div>
  {#if list.user && list.pending.length && !connecting}
    <small>{t('tracking.pending', { n: list.pending.length })}</small>
    {#each jobs as { job, m }}
      <button
        class="job"
        title={t('dialogs.match.title')}
        disabled={!m || !!list.busy}
        onclick={() => m && dialogs.show('match', { m })}
      >
        <ScanSearch size={16} />{job.title} · {place(job)}
      </button>
    {/each}
  {/if}
</div>

<style>
  .list {
    margin-top: 0.9rem;
  }
  .heading,
  .actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.85rem;
  }
  .heading {
    justify-content: space-between;
  }
  h3 {
    margin: 0;
  }
  span {
    color: var(--info);
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
  }
  small {
    display: block;
    margin-top: 0.4rem;
    line-height: 1.5;
  }
  .error {
    color: var(--alert);
  }
  .actions,
  .job {
    margin-top: 0.75rem;
  }
  .actions small {
    flex: 1 1 12rem;
  }
  .job {
    text-align: left;
    overflow-wrap: anywhere;
  }
</style>
