<script lang="ts">
  import { Upload } from '@lucide/svelte'
  import { restore } from '../commands/history'
  import { clock, dayInSentence, tag } from '../lib/format'
  import { t, type Key } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  const copy = dialogs.copy!
  let keep = $state<'furthest' | 'mine' | 'copy'>('furthest')
  const options = ['furthest', 'mine', 'copy'] as const
  const other = copy.conflicts || copy.absent || copy.collections || copy.orders || copy.scenes
  const at = ([position, watched]: [number, boolean]) =>
    watched ? t('dialogs.restore.watched') : position ? clock(position) : t('dialogs.restore.unstarted')
</script>

{#snippet fact(key: Key, n: number)}
  <li>
    {#each t(key, { n }).split('{count}') as part, i}{#if i}<b>{n}</b>{/if}{part}{/each}
  </li>
{/snippet}

<p>{t('dialogs.restore.text', { day: dayInSentence(copy.created), n: copy.total })}</p>
<ul class="facts">
  {#if copy.fresh || !other}{@render fact('dialogs.restore.fresh', copy.fresh)}{/if}
  {#if copy.conflicts}{@render fact('dialogs.restore.conflicts', copy.conflicts)}{/if}
  {#if copy.absent}{@render fact('dialogs.restore.absent', copy.absent)}{/if}
  {#if copy.collections}{@render fact('dialogs.restore.collections', copy.collections)}{/if}
  {#if copy.orders}{@render fact('dialogs.restore.orders', copy.orders)}{/if}
  {#if copy.scenes}{@render fact('dialogs.restore.scenes', copy.scenes)}{/if}
</ul>
{#if copy.conflicts}
  <table>
    <thead>
      <tr>
        <th>{t('fields.episode')}</th>
        <th>{t('dialogs.restore.here')}</th>
        <th>{t('dialogs.restore.inCopy')}</th>
      </tr>
    </thead>
    <tbody>
      {#each copy.examples as e}
        <tr>
          <td>{e.title}<br /><small>{tag(e)}</small></td>
          <td>{at(e.mine)}</td>
          <td>{at(e.copy)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <fieldset class="choices">
    <legend>{t('dialogs.restore.differ')}</legend>
    {#each options as o}
      <label>
        <input type="radio" name="keep" value={o} bind:group={keep} />{t(`dialogs.restore.keep.${o}`)}
      </label>
    {/each}
  </fieldset>
{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" onclick={() => restore(copy.path, keep)}
    ><Upload />{t('dialogs.restore.confirm')}</button
  >
</div>
