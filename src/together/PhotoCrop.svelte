<script lang="ts">
  import { onMount } from 'svelte'
  import { Minus, Plus, RotateCcw } from '@lucide/svelte'
  import { drawPhoto, frame, openPhoto, shrink } from '../lib/photo'
  import { t } from '../lib/i18n'

  let { file, onfinish }: { file: File; onfinish: (photo?: string) => void } = $props()
  let modal: HTMLDialogElement
  let canvas: HTMLCanvasElement
  let image = $state.raw<ImageBitmap>()
  let crop = $state.raw<ReturnType<typeof frame>>()
  let zoom = $state(100)
  let failed = $state(false)
  let pointer: { id: number; x: number; y: number } | undefined

  onMount(() => {
    modal.showModal()
    let closed = false
    openPhoto(file)
      .then((bitmap) => {
        if (closed) return bitmap.close()
        image = bitmap
        crop = frame(bitmap)
        canvas.focus()
      })
      .catch(() => {
        if (!closed) failed = true
      })
    return () => {
      closed = true
      image?.close()
    }
  })

  $effect(() => {
    if (image && crop) drawPhoto(canvas, image, crop)
  })

  function adjust(value: number, dx = 0, dy = 0) {
    if (!image || !crop) return
    zoom = Math.min(500, Math.max(100, value))
    crop = frame(
      image,
      zoom / 100,
      crop.left + (0.5 - dx) * crop.side,
      crop.top + (0.5 - dy) * crop.side,
    )
  }
  function start(e: PointerEvent) {
    if (!e.isPrimary || e.button !== 0) return
    canvas.setPointerCapture(e.pointerId)
    pointer = { id: e.pointerId, x: e.clientX, y: e.clientY }
  }
  function drag(e: PointerEvent) {
    if (!pointer || pointer.id !== e.pointerId) return
    const size = canvas.getBoundingClientRect().width
    adjust(zoom, (e.clientX - pointer.x) / size, (e.clientY - pointer.y) / size)
    pointer.x = e.clientX
    pointer.y = e.clientY
  }
  function move(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.1 : 0.02
    switch (e.key) {
      case 'ArrowLeft':
        adjust(zoom, -step)
        break
      case 'ArrowRight':
        adjust(zoom, step)
        break
      case 'ArrowUp':
        adjust(zoom, 0, -step)
        break
      case 'ArrowDown':
        adjust(zoom, 0, step)
        break
      case '+':
        adjust(zoom + 10)
        break
      case '-':
        adjust(zoom - 10)
        break
      default:
        return
    }
    e.preventDefault()
  }
  let result: string | undefined
  function apply() {
    if (!image || !crop) return
    try {
      result = shrink(image, crop)
    } catch {
      failed = true
      return
    }
    modal.close()
  }
</script>

<dialog bind:this={modal} aria-label={t('room.photo.crop')} onclose={() => onfinish(result)}>
  <header>
    <h2>{t('room.photo.crop')}</h2>
    <button
      class="icon"
      type="button"
      aria-label={t('room.photo.reset')}
      title={t('room.photo.reset')}
      onclick={() => {
        if (image) {
          zoom = 100
          crop = frame(image)
        }
      }}><RotateCcw size={18} /></button
    >
  </header>
  <div class={['preview', { failed }]}>
    <canvas
      bind:this={canvas}
      width="640"
      height="640"
      tabindex="0"
      aria-label={t('room.photo.move')}
      onpointerdown={start}
      onpointermove={drag}
      onlostpointercapture={() => (pointer = undefined)}
      onkeydown={move}
      onwheel={(e) => {
        e.preventDefault()
        adjust(zoom - Math.sign(e.deltaY) * 10)
      }}
    ></canvas>
  </div>
  {#if failed}
    <p role="alert">{t('room.photo.failed')}</p>
  {:else}
    <p>{t('room.photo.move')}</p>
    <div class="zoom">
      <button
        type="button"
        class="icon"
        aria-label={t('room.photo.zoom') + ' −'}
        disabled={zoom === 100}
        onclick={() => adjust(zoom - 10)}><Minus size={18} /></button
      >
      <input
        type="range"
        aria-label={t('room.photo.zoom')}
        min="100"
        max="500"
        step="1"
        value={zoom}
        aria-valuetext={zoom + '%'}
        oninput={(e) => adjust(e.currentTarget.valueAsNumber)}
      />
      <button
        type="button"
        class="icon"
        aria-label={t('room.photo.zoom') + ' +'}
        disabled={zoom === 500}
        onclick={() => adjust(zoom + 10)}><Plus size={18} /></button
      >
      <output>{zoom}%</output>
    </div>
  {/if}
  <footer>
    <button type="button" class="btn plain" onclick={() => modal.close()}>{t('common.cancel')}</button>
    <button type="button" class="btn primary" disabled={!image || failed} onclick={apply}
      >{t('room.photo.apply')}</button
    >
  </footer>
</dialog>

<style>
  dialog {
    width: min(30rem, 90vw);
    padding: 1.25rem 1.6rem;
  }
  header,
  footer,
  .zoom {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }
  header {
    justify-content: space-between;
    margin-bottom: 0.8rem;
  }
  h2 {
    font-size: 1.35rem;
    margin: 0;
  }
  .preview {
    position: relative;
    width: min(21rem, 100%, calc(100dvh - 19rem));
    aspect-ratio: 1;
    margin: auto;
    border-radius: 0.85rem;
    overflow: hidden;
    background: var(--control);
  }
  .preview::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    border: 2px solid #fff;
    box-shadow: 0 0 0 25rem #080711ad;
    pointer-events: none;
  }
  .preview:focus-within {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }
  .failed {
    display: none;
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
    outline: none;
  }
  canvas:active {
    cursor: grabbing;
  }
  p {
    font-size: 0.94rem;
    margin: 0.85rem 0 0.4rem;
    text-align: center;
  }
  .zoom input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  output {
    width: 3.3rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  footer {
    justify-content: flex-end;
    margin-top: 0.8rem;
  }
</style>
