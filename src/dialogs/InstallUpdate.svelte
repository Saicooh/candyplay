<script lang="ts">
  import { Download, RotateCw } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import ResourceLink from '../settings/ResourceLink.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { updates } from '../state/updates.svelte'
  let { found, installation, failed } = $derived(updates)
  let downloading = $derived(installation.stage === 'downloading')
  let installing = $derived(installation.stage === 'installing')
</script>

{#if found}
  <p>{t('dialogs.update.text', { version: found.version, current: found.currentVersion })}</p>
  {#if downloading || installing}
    <div class="transfer">
      <strong role="status">{updates.status}</strong>
      {#if installation.percent !== undefined}
        <span>{t('settings.percent', { n: installation.percent })}</span>
      {/if}
    </div>
    <progress aria-label={updates.status} max="100" value={installation.percent}></progress>
    {#if downloading}<p>
        {t(updates.restarting ? 'dialogs.update.deferNote' : 'updates.background')}
      </p>{/if}
  {:else}
    {#if failed}
      <div role="alert">{updates.status}</div>
      <ResourceLink target="latest" title={t('updates.installer')} />
    {:else if installation.stage === 'ready'}
      <p class="ready" role="status">{updates.status}</p>
    {/if}
    <p>{t('dialogs.update.note')}</p>
  {/if}
  {#if !installing}
    <div class="actions end">
      <button class="btn plain" onclick={dialogs.close}>
        {t(downloading && updates.restarting ? 'dialogs.update.defer' : 'dialogs.update.later')}
      </button>
      {#if !downloading}
        <button class="btn primary" disabled={updates.blocked} onclick={updates.install}>
          {#if installation.stage === 'available'}<Download />{:else}<RotateCw />{/if}
          {updates.action}
        </button>
      {/if}
    </div>
  {/if}
{/if}

<style>
  .transfer {
    display: flex;
    justify-content: space-between;
    font-variant-numeric: tabular-nums;
  }
  progress {
    display: block;
    width: 100%;
    accent-color: var(--accent);
    margin: 0.6rem 0 1rem;
  }
  [role='alert'] {
    color: var(--alert);
  }
  .ready {
    color: var(--info);
  }
</style>
