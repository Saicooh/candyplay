<script lang="ts">
  import { ImagePlus, Trash2 } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { shrink } from '../lib/photo'
  import type { Card } from '../lib/rooms'
  import Face from './Face.svelte'
  let { who, onchange }: { who: Card; onchange: (picture: string) => void } = $props()
  let input: HTMLInputElement
  let failed = $state(false)
  let busy = $state(false)
  async function choose() {
    const file = input.files?.[0]
    input.value = ''
    if (!file) return
    failed = false
    busy = true
    try {
      onchange(await shrink(file))
    } catch {
      failed = true
    } finally {
      busy = false
    }
  }
</script>

<div class="photo" role="group" aria-label={t('room.photo.title')}>
  <Face {who} size={4.2} />
  <div>
    <span class="title">{t('room.photo.title')}</span>
    <div class="buttons">
      <button type="button" class="btn" disabled={busy} onclick={() => input.click()}>
        <ImagePlus size={18} />{t(who.picture ? 'room.photo.change' : 'room.photo.choose')}
      </button>
      {#if who.picture}
        <button
          type="button"
          class="icon"
          aria-label={t('room.photo.remove')}
          title={t('room.photo.remove')}
          onclick={() => onchange('')}><Trash2 size={18} /></button
        >
      {/if}
    </div>
    {#if failed}<small role="alert">{t('room.photo.failed')}</small>{/if}
  </div>
  <input
    bind:this={input}
    type="file"
    accept="image/png,image/jpeg,image/webp,image/avif,image/bmp,image/gif"
    hidden
    onchange={choose}
  />
</div>

<style>
  .photo {
    display: flex;
    align-items: center;
    gap: 1.1rem;
  }
  .photo > div {
    display: grid;
    gap: 0.5rem;
    min-width: 0;
  }
  .title {
    font-weight: 600;
  }
  .buttons {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  .buttons .btn {
    width: auto;
    height: 2.5rem;
    padding: 0 1rem;
    gap: 0.6rem;
    font-size: 0.95rem;
  }
  .buttons .icon {
    width: 2.5rem;
    height: 2.5rem;
    padding: 0;
  }
  small {
    color: var(--alert);
    line-height: 1.35;
  }
</style>
