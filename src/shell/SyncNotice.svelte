<script lang="ts">
  import { Star, Undo2, X } from '@lucide/svelte'
  import { locale, t } from '../lib/i18n'
  import { tag } from '../lib/format'
  import { lists } from '../state/tracking.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { playback } from '../commands/playback.svelte'

  // The player covers the library. Begin the timeout only after the viewer returns.
  let updates = $derived(
    lists
      .flatMap((list) => {
        const item = list.recent.find((r) => r.key === list.notify)
        return item ? [{ list, item }] : []
      })
      .sort((a, b) => b.item.key - a.item.key),
  )
  let latest = $derived(updates[0]?.item)
  let group = $derived(
    updates.filter(
      ({ item }) =>
        item.title === latest.title &&
        item.season === latest.season &&
        item.after.progress === latest.after.progress,
    ),
  )
  let rate = $derived(group.some(({ item }) => item.after.status === 'finished' && !item.after.score))
  let visible = $derived(latest && !playback.active && !lists.some((list) => list.busy))
  let hovering = $state(false)
  let focused = $state(false)

  function dismiss() {
    for (const { list } of group) list.notify = 0
    hovering = focused = false
  }
  function open(undo: boolean) {
    const ids = Object.fromEntries(group.map(({ list, item }) => [list.provider, item.after.mediaId]))
    void dialogs.show('activity', { review: { title: latest.title, season: latest.season, ids, undo } })
    dismiss()
  }

  $effect(() => {
    if (!visible || hovering || focused) return
    const timer = setTimeout(dismiss, rate ? 25000 : 12000)
    return () => clearTimeout(timer)
  })
</script>

{#if visible}
  <div
    class="toast sync"
    role="status"
    onpointerenter={() => (hovering = true)}
    onpointerleave={() => (hovering = false)}
    onfocusin={() => (focused = true)}
    onfocusout={() => (focused = false)}
  >
    <div>
      <strong>{latest.title}</strong>
      <small
        >{t('tracking.sent', {
          episode: tag({ season: latest.season, episode: latest.after.progress }),
          service: new Intl.ListFormat(locale).format(group.map(({ list }) => list.name)),
        })}</small
      >
    </div>
    {#if rate}
      <button class="btn primary" onclick={() => open(false)}
        ><Star size={16} />{t('tracking.rate')}</button
      >
    {/if}
    <button class="undo" onclick={() => open(true)}><Undo2 size={16} />{t('tracking.undo')}</button>
    <button class="icon" aria-label={t('app.dismiss')} onclick={dismiss}><X size={19} /></button>
  </div>
{/if}

<style>
  .toast.sync {
    width: max-content;
    max-width: min(90vw, 46rem);
    padding: 0.9rem 1rem 0.9rem 1.25rem;
    gap: 0.85rem;
  }
  .sync div {
    min-width: 0;
  }
  strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    display: block;
    color: var(--secondary);
    margin-top: 0.15rem;
  }
  .btn,
  .undo {
    font-size: 0.95rem;
    flex: none;
  }
  .btn {
    min-height: 2.35rem;
    padding-inline: 0.95rem;
  }
</style>
