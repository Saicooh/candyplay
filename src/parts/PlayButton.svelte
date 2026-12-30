<script lang="ts">
  import { Eye, FolderOpen, RotateCcw, Play, RefreshCw } from '@lucide/svelte'
  import { details } from '../commands/episodes'
  import { playOrLocate } from '../commands/playback.svelte'
  import { episodeName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { started } from '../lib/series'
  import type { Media } from '../lib/types'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  /** `cover` fills the parent. Over an image, the action appears on hover or focus. */
  let { m, cover }: { m: Media; cover?: 'image' | 'across' } = $props()
  let lost = $derived(library.unavailable(m))
  let ready = $derived(started(m) && !m.watched && !lost)
  let preview = $derived(m.sample && !lost)
  const activate = () => (preview ? details(m) : playOrLocate(m))
  let action = $derived(
    preview
      ? t(router.hidden(m) ? 'actions.reveal' : 'menus.details')
      : library.offline(m)
        ? t('actions.retry')
        : lost
          ? t('actions.locate')
          : m.watched
            ? t('actions.again')
            : m.position
              ? t('actions.resume')
              : t('actions.play'),
  )
</script>

{#snippet label()}
  {#if preview}<Eye />{:else if library.offline(m)}<RefreshCw />{:else if lost}<FolderOpen
    />{:else if m.watched}<RotateCcw />{:else}<Play fill="currentColor" />{/if}{action}
{/snippet}

{#if cover}
  <button
    class={['playable', cover, { ready }]}
    data-media={m.id}
    aria-label={action + ' ' + episodeName(m)}
    onclick={activate}><span>{@render label()}</span></button
  >
{:else}
  <button class={['btn outline play', { primary: ready }]} data-media={m.id} onclick={activate}>
    {@render label()}
  </button>
{/if}

<style>
  .playable {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    border-radius: inherit;
  }
  .playable.across {
    /* Leave room for the two buttons at the end of the row. */
    padding: 0 6.3rem 0 0;
    justify-content: end;
  }
  .playable:focus-visible {
    outline-offset: -3px;
  }
  .playable span {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.95rem;
    border-radius: 5rem;
    background: #111116e0;
    color: white;
    font-size: 0.93rem;
    font-weight: 600;
  }
  .image span {
    opacity: 0;
    transition: opacity 0.15s;
  }
  .across span {
    justify-content: center;
    min-width: 9.4rem;
    padding-block: 0.4rem;
    border: 1px solid color-mix(in srgb, var(--fg) 18%, transparent);
    border-radius: 0.5rem;
    background: transparent;
    color: var(--fg);
  }
  .across:hover span {
    background: color-mix(in srgb, var(--fg) 8%, transparent);
  }
  .across.ready span {
    border-color: transparent;
    background: var(--fg);
    color: var(--bg);
  }
  .playable:is(:hover, :focus-visible) span {
    opacity: 1;
  }
  .playable :global(svg) {
    width: 1rem;
    height: 1rem;
  }
  @media (max-width: 1040px) {
    .playable.across {
      padding-right: 5.7rem;
    }
    /* Keep only the icon. The label is still the accessible name. */
    .across span {
      min-width: 0;
      width: 2.4rem;
      gap: 0;
      padding-inline: 0;
      font-size: 0;
    }
  }
</style>
