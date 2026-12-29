<script lang="ts">
  import { t } from '../lib/i18n'
  import { native } from '../state/native'
  import { lists } from '../state/tracking.svelte'
  import Discord from './Discord.svelte'
  import ListSync from './ListSync.svelte'
</script>

<div class="settings-layout even">
  <section>
    <h2>{t('tracking.title')}</h2>
    <p>{t('tracking.note')}</p>
    {#if native}
      {#each lists as list}<ListSync {list} />{/each}
    {:else}
      <p>{t('settings.integrationsNote')}</p>
    {/if}
  </section>
  <section>
    <h2>Discord</h2>
    <Discord />
  </section>
</div>

<style>
  p {
    color: var(--secondary);
    margin-bottom: 1.25rem;
    line-height: 1.5;
  }
</style>
