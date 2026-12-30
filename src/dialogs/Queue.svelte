<script lang="ts">
  import Playlists from './Playlists.svelte'
  import { ChevronDown, ChevronUp, Play, X } from '@lucide/svelte'
  import { playQueue } from '../commands/playback.svelte'
  import { place } from '../lib/format'
  import { t } from '../lib/i18n'
  import { reorder, unfold } from '../parts/motion'
  import { dialogs } from '../state/dialogs.svelte'
  import { queue } from '../state/queue.svelte'
  let list = $derived(queue.items)
  let rows: HTMLElement | undefined = $state()
  const move = (i: number, step: number) => reorder(rows!, i, () => queue.move(i, step))
</script>

<Playlists />
{#if list.length}
  <p>{t('dialogs.queue.count', { n: list.length })}</p>
  <ol class="list" bind:this={rows}>
    {#each list as m, i (m.id)}
      <li transition:unfold>
        <span class="number">{i + 1}</span>
        <div class="grow">
          <h3>{m.title}</h3>
          <p>{place(m)}</p>
        </div>
        <button
          class="icon"
          disabled={!i}
          aria-label={t('dialogs.queue.up', { title: m.title })}
          onclick={() => move(i, -1)}
        >
          <ChevronUp />
        </button>
        <button
          class="icon"
          disabled={i === list.length - 1}
          aria-label={t('dialogs.queue.down', { title: m.title })}
          onclick={() => move(i, 1)}
        >
          <ChevronDown />
        </button>
        <button
          class="icon"
          aria-label={t('dialogs.queue.remove', { title: m.title })}
          onclick={() => queue.remove(m.id)}
        >
          <X />
        </button>
      </li>
    {/each}
  </ol>
  <div class="actions end">
    <button class="btn plain first" onclick={queue.clear}>{t('dialogs.queue.clear')}</button>
    <button class="btn plain" onclick={dialogs.close}>{t('common.close')}</button>
    <button class="btn primary" onclick={playQueue}>
      <Play size={18} fill="currentColor" />{t('actions.play')}
    </button>
  </div>
{:else}
  <p>{t('dialogs.queue.empty')}</p>
  <div class="actions end">
    <button class="btn primary" onclick={dialogs.close}>{t('common.close')}</button>
  </div>
{/if}

<style>
  /* The row being moved passes over the other one. */
  li {
    position: relative;
  }
</style>
