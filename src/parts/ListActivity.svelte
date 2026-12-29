<script lang="ts">
  import { ScanSearch, Settings2 } from '@lucide/svelte'
  import type { ListIds, Lookup } from '../lib/activity'
  import { t } from '../lib/i18n'
  import type { Media } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { router } from '../state/router.svelte'
  import { lists } from '../state/tracking.svelte'
  import ActivityRow from './ActivityRow.svelte'

  let {
    ids,
    lookup,
    media,
    review,
  }: { ids: ListIds; lookup: Lookup; media?: Media; review?: 'undo' | 'score' } = $props()
  let connected = $derived(
    lists.filter((list) => list.user && list.accountId && (!review || ids[list.provider])),
  )
  let issue = $derived(lists.find((list) => list.issue)?.issue)
  function settings() {
    dialogs.close()
    router.go('settings', 'integrations')
  }
</script>

<div class="activity-panel">
  {#if connected.length}
    {#each connected as list (list.provider)}
      {#key `${list.accountId}-${ids[list.provider]}`}
        <ActivityRow {list} id={ids[list.provider]} {lookup} {review} />
      {/key}
    {/each}
    {#if media && !lookup.busy && connected.some((list) => !ids[list.provider])}
      <button class="btn outline" onclick={() => media && dialogs.show('match', { m: media })}>
        <ScanSearch size={16} />{t('dialogs.match.title')}
      </button>
    {/if}
    <div class="note">
      <span>{t('dialogs.activity.note')}</span>
      <button
        aria-label={t('settings.sections.integrations')}
        title={t('settings.sections.integrations')}
        class="icon"
        onclick={settings}><Settings2 size={17} /></button
      >
    </div>
  {:else if lists.some((list) => list.busy)}
    <span role="status">{t('dialogs.activity.loading')}</span>
  {:else}
    <div class="connect">
      <div class="brands"><img src="/myanimelist.svg" alt="" /><img src="/anilist.png" alt="" /></div>
      <span>
        {#if issue}<b role="alert">{issue}</b>{/if}
        {t('dialogs.activity.connect')}
      </span>
      <button class="btn outline" onclick={settings}
        ><Settings2 size={16} />{t('settings.sections.integrations')}</button
      >
    </div>
  {/if}
</div>

<style>
  .activity-panel {
    display: grid;
    gap: 0.78rem;
    min-width: 0;
  }
  .note,
  .connect,
  .brands {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
  .note,
  .connect {
    color: var(--secondary);
    line-height: 1.45;
  }
  .note {
    font-size: 0.92rem;
    justify-content: space-between;
  }
  .note .icon {
    width: 2rem;
    height: 2rem;
    flex: none;
  }
  .connect {
    flex-wrap: wrap;
    padding: 1rem;
    border: 1px solid var(--line);
    border-radius: 0.75rem;
  }
  .connect span {
    flex: 1 1 15rem;
  }
  .connect b {
    display: block;
    font-weight: inherit;
    color: var(--alert);
  }
  .brands {
    gap: 0.36rem;
  }
  .brands img {
    width: 1.8rem;
    border-radius: 0.4rem;
  }
  .btn {
    justify-self: start;
    font-size: 0.94rem;
    min-height: 2.45rem;
    padding-inline: 0.85rem;
  }
</style>
