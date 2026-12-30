<script lang="ts">
  import { ArrowLeftRight, History } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { lists } from '../state/tracking.svelte'
  import Discord from './Discord.svelte'
  import ListSync from './ListSync.svelte'
  import Together from './Together.svelte'
  import Toggle from './Toggle.svelte'
  let prefs = $derived(preferences.draft!)
</script>

<div class="settings-layout even">
  <section>
    <h2>{t('tracking.title')}</h2>
    <p>{t('tracking.note')}</p>
    <label>
      {t('tracking.threshold')}
      <span class="range">
        <input
          type="range"
          min="10"
          max="100"
          bind:value={prefs.syncPercent}
          aria-valuetext={t('settings.percent', { n: prefs.syncPercent })}
        />
        {t('settings.percent', { n: prefs.syncPercent })}
      </span>
    </label>
    {#if native}
      <Toggle name="manualSync" title={t('tracking.manual')} note={t('tracking.manualNote')} />
      {#each lists as list}<ListSync {list} />{/each}
      {#if lists.some((list) => list.accountId)}
        <button
          class="btn outline merge"
          aria-haspopup="dialog"
          disabled={lists.some((list) => list.busy)}
          onclick={() => dialogs.show('merge')}
        >
          <ArrowLeftRight size={18} />{t('dialogs.merge.title')}
        </button>
      {/if}
      <button
        class="btn outline merge"
        aria-haspopup="dialog"
        onclick={() => dialogs.show('syncHistory')}
      >
        <History size={18} />{t('dialogs.syncHistory.title')}
      </button>
    {:else}
      <p>{t('settings.integrationsNote')}</p>
    {/if}
  </section>
  <section>
    <h2>Discord</h2>
    <Discord />
  </section>
</div>
<Together />

<style>
  .merge {
    margin-top: 1rem;
    width: 100%;
    font-size: 0.95rem;
  }
  p {
    color: var(--secondary);
    margin-bottom: 1.25rem;
    line-height: 1.5;
  }
</style>
