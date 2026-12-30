<script lang="ts">
  import { Check, FolderSearch, Play, X } from '@lucide/svelte'
  import type { Snippet } from 'svelte'
  import { playback } from '../commands/playback.svelte'
  import { findFile, join } from '../commands/room.svelte'
  import { episodeTitle } from '../lib/format'
  import { t } from '../lib/i18n'
  import { leave } from '../parts/motion'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import Face from '../together/Face.svelte'
  /** What to show when the room has nothing to say. */
  let { children }: { children: Snippet } = $props()

  // The room's own page already shows all this.
  let view = $derived(
    room.view?.status === 'in' && router.page !== 'together' && !playback.active ? room.view : undefined,
  )
  let knock = $derived(room.hosting ? view?.knocks[0] : undefined)
  // Whoever has just watched it doesn't have to be told.
  let watched = $derived(room.taking && room.visited === room.n)
  let episode = $derived(
    view?.episode && room.n !== room.dismissed && !watched && !room.due && !room.looking
      ? view.episode
      : undefined,
  )
  let going = $derived(view?.people.some((p) => p.here && p.player !== 'away'))
  let text = $derived.by(() => {
    if (!episode || !view) return ''
    const values = { episode: episodeTitle(episode) }
    if (!room.ready) return t('room.notice.missing', values)
    if (room.visited === room.n) return going ? t('room.notice.left', values) : ''
    const { last } = view
    const name = last?.kind === 'media' && last.by !== view.me ? room.nameOf(last.by) : ''
    return name ? t('room.notice.put', { ...values, name }) : t('room.notice.now', values)
  })
</script>

{#if knock}
  <div class="toast" role="status" out:leave>
    <Face who={knock} size={2.3} />
    <b>{t('room.knock.text', { name: knock.name })}</b>
    <button class="btn primary" onclick={() => room.send({ type: 'admit', id: knock.id })}
      ><Check size={18} />{t('room.knock.admit')}</button
    >
    <button class="btn" onclick={() => room.send({ type: 'deny', id: knock.id })}
      ><X size={18} />{t('room.knock.deny')}</button
    >
  </div>
{:else if text}
  <div class="toast" role="status" out:leave>
    <b>{text}</b>
    {#if room.ready}
      <button class="btn primary" onclick={join}
        ><Play size={16} fill="currentColor" />{t(
          room.visited === room.n ? 'room.action.back' : 'room.action.join',
        )}</button
      >
    {:else}
      <button class="btn primary" onclick={findFile}
        ><FolderSearch size={18} />{t('room.action.find')}</button
      >
    {/if}
    <button class="icon" aria-label={t('app.dismiss')} onclick={() => (room.dismissed = room.n ?? 0)}
      ><X size={19} /></button
    >
  </div>
{:else}{@render children()}{/if}

<style>
  .toast {
    width: max-content;
    max-width: min(94vw, 56rem);
    flex-wrap: wrap;
    gap: 0.85rem;
    padding: 0.85rem 1rem 0.85rem 1.2rem;
  }
  b {
    max-width: 30rem;
    font-weight: 600;
  }
  .btn {
    min-height: 2.4rem;
    padding-inline: 0.95rem;
    font-size: 0.95rem;
  }
</style>
