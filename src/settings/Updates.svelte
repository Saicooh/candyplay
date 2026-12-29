<script lang="ts">
  import { t } from '../lib/i18n'
  import { updates } from '../state/updates.svelte'
  import ResourceLink from './ResourceLink.svelte'
  import Toggle from './Toggle.svelte'
  let { found, looking, result, installed, installation } = $derived(updates)
</script>

<h2>{t('updates.title')}</h2>
{#if installed}
  <Toggle name="updates" title={t('updates.auto')} note={t('updates.autoNote')} />
{/if}
<div class="line">
  <small role="status">
    {#if found}{updates.status}
    {:else if looking}<span class="skeleton">{t('updates.looking')}</span>
    {:else if result}{t(result === 'latest' ? 'updates.latest' : 'updates.failed')}
    {:else if installed === false}{t('updates.manual')}{/if}
  </small>
  {#if found}
    <button class="btn primary" onclick={updates.offer}>
      {t(installation.stage === 'downloading' ? 'updates.progress' : 'updates.install')}
    </button>
  {:else if installed}
    <button class="btn plain" disabled={looking} onclick={() => updates.look()}
      >{t('updates.look')}</button
    >
  {/if}
</div>
{#if installed === false || result === 'failed' || updates.failed}
  <div><ResourceLink target="latest" title={t('updates.installer')} /></div>
{/if}

<style>
  h2 {
    margin-top: 2rem;
  }
  .line {
    border-bottom: 0;
  }
</style>
