<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { CircleCheck, ExternalLink, Unlink, RefreshCw, ScanSearch, Undo2 } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { episodeTitle } from '../lib/format'
  import { identity } from '../lib/artwork'
  import type { ListSync } from '../state/tracking.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'

  let { list }: { list: ListSync } = $props()
  let confirming = $state(false)
  let latest = $derived(list.recent.find((r) => r.after.revision))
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

<div class="box sync-card" role="group" aria-label={list.name}>
  <div class="account">
    <div class="service">
      <img class="mark" src={list.provider === 'mal' ? '/myanimelist.svg' : '/anilist.png'} alt="" />
      <div class="identity">
        <h3>{list.name}</h3>
        {#if list.user}
          <div class="user"><CircleCheck size={15} />{list.user}</div>
        {/if}
      </div>
    </div>
    {#if connecting}
      <button
        class="btn outline"
        onclick={() => invoke('tracking_cancel', { provider: list.provider }).catch(notices.fail)}
      >
        {t('common.cancel')}
      </button>
    {:else if list.user && !confirming}
      <button class="btn outline disconnect" disabled={!!list.busy} onclick={disconnect}>
        <Unlink size={15} />{t('tracking.disconnect')}
      </button>
    {:else if !list.user && list.configured}
      <button class="btn outline" disabled={!!list.busy} onclick={() => list.run('connect')}>
        <ExternalLink size={16} />{t('tracking.connect', { service: list.name })}
      </button>
    {/if}
  </div>
  {#if connecting}
    <small role="status">{t('tracking.wait')}</small>
  {:else if list.user && confirming}
    <small class="error">{t('tracking.confirm')}</small>
    <div class="actions">
      <button class="btn" onclick={() => (confirming = false)}>{t('common.cancel')}</button>
      <button class="btn outline disconnect" disabled={!!list.busy} onclick={disconnect}>
        <Unlink size={15} />{t('tracking.disconnect')}
      </button>
    </div>
  {:else if !list.user && !list.configured && !list.busy && !list.issue}
    <small>{t('native.tracking.unavailable', { service: list.name })}</small>
  {/if}
  <div role="status">
    {#if list.busy === 'sync'}<small class="skeleton">{t('tracking.syncing')}</small>
    {:else if list.issue}<small class="error">{list.issue}</small>
    {:else if list.user && !list.pending.length && !connecting}
      <small class="settled">{t('tracking.settled')}</small>{/if}
  </div>
  {#if list.user && !connecting && !confirming}
    <div class="links">
      {#if !list.pending.length && list.configured}
        <button disabled={!!list.busy} onclick={() => list.run('connect')}>
          <RefreshCw size={15} />{t('tracking.renew')}
        </button>
      {/if}
      {#if latest}
        <button
          disabled={!!list.busy}
          title={latest.season
            ? episodeTitle({ ...latest, episode: latest.after.progress })
            : latest.title}
          onclick={() =>
            dialogs.show('activity', {
              review: {
                title: latest.title,
                season: latest.season,
                ids: { [list.provider]: latest.after.mediaId },
                undo: true,
              },
            })}
        >
          <Undo2 size={15} />{t('tracking.undoEpisode')}
        </button>
      {/if}
    </div>
  {/if}
  {#if list.user && list.pending.length && !connecting}
    <small>{t('tracking.pending', { n: list.pending.length })}</small>
    {#if !confirming}
      <div class="actions">
        {#if !preferences.saved.manualSync}
          <button class="btn outline" disabled={!!list.busy} onclick={() => list.sync()}>
            <RefreshCw size={16} />{t('tracking.retry')}
          </button>
        {/if}
        <button class="btn" disabled={!!list.busy} onclick={() => list.run('connect')}
          >{t('tracking.renew')}</button
        >
      </div>
    {/if}
    {#each jobs as { job, m }}
      <button
        class="job"
        title={t('dialogs.match.title')}
        disabled={!m || !!list.busy}
        onclick={() => m && dialogs.show('match', { m })}
      >
        <ScanSearch size={16} />{episodeTitle(job)}
      </button>
      {#if preferences.saved.manualSync && !confirming}
        <div class="actions">
          <button class="btn outline" disabled={!m || !!list.busy} onclick={() => list.run('sync', job)}
            >{t('tracking.send')}</button
          >
          <button class="btn plain" disabled={!!list.busy} onclick={() => list.run('sync', job, true)}
            >{t('tracking.discard')}</button
          >
        </div>
      {/if}
    {/each}
  {/if}
</div>

<style>
  .sync-card {
    margin-top: 0.75rem;
    overflow-wrap: anywhere;
  }
  .account,
  .actions,
  .service,
  .user {
    display: flex;
    align-items: center;
    gap: 0.85rem;
  }
  .account,
  .actions {
    flex-wrap: wrap;
  }
  .account {
    justify-content: space-between;
  }
  .service,
  .identity {
    min-width: 0;
  }
  .mark {
    flex: none;
    width: 2.9rem;
    height: 2.9rem;
    border-radius: 0.72rem;
  }
  .user {
    color: var(--info);
    font-size: 0.92rem;
    gap: 0.35rem;
    margin-top: 0.12rem;
  }
  .sync-card :global(svg) {
    flex: none;
  }
  .btn {
    min-height: 2.3rem;
    padding: 0.4rem 0.8rem;
    gap: 0.5rem;
    font-size: 0.9rem;
    white-space: normal;
    max-width: 100%;
  }
  .disconnect {
    color: var(--secondary);
    border-color: var(--line);
  }
  .disconnect:enabled:hover {
    color: var(--accent);
    border-color: currentColor;
    background: var(--active);
  }
  small {
    display: block;
    margin-top: 0.55rem;
    line-height: 1.5;
  }
  .settled {
    margin-top: 0.85rem;
    padding-top: 0.7rem;
    border-top: 1px solid var(--line);
  }
  .links:not(:empty) {
    display: flex;
    flex-wrap: wrap;
    gap: 0.55rem 1.25rem;
    margin-top: 0.65rem;
  }
  .links button {
    color: var(--accent);
    font-size: 0.92rem;
  }
  .links button:hover {
    color: var(--fg);
  }
  .error {
    color: var(--alert);
  }
  .actions,
  .job {
    margin-top: 0.75rem;
  }
  .job {
    text-align: left;
    max-width: 100%;
  }
</style>
