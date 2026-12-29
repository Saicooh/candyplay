<script lang="ts">
  import { CircleArrowUp, CircleCheck, CircleAlert, Download, X } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { updates } from '../state/updates.svelte'
  let { found, installation, failed } = $derived(updates)
  let downloading = $derived(installation.stage === 'downloading')
  let ready = $derived(installation.stage === 'ready')
</script>

{#if found && !updates.dismissed && installation.stage !== 'installing'}
  <aside class="quick-update" aria-label={t('updates.title')}>
    <span class={['symbol', { ready, failed }]}>
      {#if failed}<CircleAlert />{:else if ready}<CircleCheck />{:else}<CircleArrowUp />{/if}
    </span>
    <div class="grow">
      <strong role="status">{updates.status}</strong>
      <p id="update-note">
        {t(downloading ? 'updates.background' : 'updates.note', { current: found.currentVersion })}
      </p>
    </div>
    {#if downloading}
      <button class="btn" title={t('updates.progress')} onclick={updates.offer}>
        {installation.percent === undefined
          ? t('updates.progress')
          : t('settings.percent', { n: installation.percent })}
      </button>
    {:else}
      <button
        class="btn primary"
        disabled={updates.blocked}
        aria-describedby="update-note"
        onclick={updates.quick}
      >
        {#if !ready}<Download size={18} />{/if}{updates.action}
      </button>
    {/if}
    <button
      class="icon"
      title={t('dialogs.update.later')}
      aria-label={t('dialogs.update.later')}
      onclick={() => (updates.dismissed = true)}><X size={18} /></button
    >
  </aside>
{/if}

<style>
  .quick-update {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.95rem 0.9rem 0.95rem 1.3rem;
    margin-bottom: 1rem;
    border-radius: 1rem;
    border: 1px solid color-mix(in srgb, var(--accent) 22%, var(--line));
    background: color-mix(in srgb, var(--accent) 5%, var(--panel));
  }
  .symbol {
    display: grid;
    place-items: center;
    width: 2.9rem;
    height: 2.9rem;
    border-radius: 50%;
    color: var(--accent);
    background: var(--active);
  }
  .symbol :global(svg) {
    width: 1.6rem;
    height: 1.6rem;
  }
  .ready {
    color: var(--info);
  }
  .failed {
    color: var(--alert);
  }
  .grow {
    overflow-wrap: anywhere;
  }
  strong {
    font-size: 1.08rem;
    font-weight: 600;
  }
  p {
    font-size: 0.94rem;
    color: var(--secondary);
    margin-top: 0.16rem;
  }
  @media (max-width: 900px) {
    .quick-update {
      padding: 0.8rem;
      gap: 0.6rem;
    }
    .symbol {
      display: none;
    }
    .btn {
      padding: 0 0.9rem;
    }
  }
</style>
