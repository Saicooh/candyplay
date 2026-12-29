<script lang="ts">
  import { version } from '../../package.json'
  import { t } from '../lib/i18n'
  import { updates } from '../state/updates.svelte'
  import Toggle from './Toggle.svelte'
  let { found, looking, result } = $derived(updates)
</script>

<h2>{t('updates.title')}</h2>
<Toggle name="updates" title={t('updates.auto')} note={t('updates.autoNote')} />
<div class="line">
  <span
    >Candyplay {version}
    <small role="status">
      {#if found}{t('updates.available', { version: found.version })}
      {:else if looking}<span class="skeleton">{t('updates.looking')}</span>
      {:else if result}{t(result === 'latest' ? 'updates.latest' : 'updates.failed')}
      {:else if !updates.installed}{t('updates.manual')}{/if}
    </small></span
  >
  {#if found}
    <button class="btn primary" onclick={updates.offer}>{t('updates.install')}</button>
  {:else if updates.installed}
    <button class="btn plain" disabled={looking} onclick={() => updates.look(true)}
      >{t('updates.look')}</button
    >
  {/if}
</div>

<style>
  h2 {
    margin-top: 2rem;
  }
  .line {
    border-bottom: 0;
  }
</style>
