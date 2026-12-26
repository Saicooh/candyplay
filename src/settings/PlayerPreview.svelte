<script lang="ts">
  import {
    Volume2,
    SkipForward,
    Pause,
    Maximize,
    ArrowLeft,
    Captions,
    Moon,
    Camera,
    RotateCcw,
    RotateCw,
    ListVideo,
    PictureInPicture2,
    Ellipsis,
  } from '@lucide/svelte'
  import { demoArt } from '../lib/example'
  import { clock, tag, progress } from '../lib/format'
  import { decimal, t } from '../lib/i18n'
  import { library } from '../state/library.svelte'
  import { artwork, cached } from '../state/artwork.svelte'
  import { router } from '../state/router.svelte'
  import Still from '../parts/Still.svelte'
  import type { Settings } from '../lib/settings'
  let {
    prefs,
    skin,
    wide = false,
    bar = true,
    subtitles = true,
  }: {
    prefs: Settings
    skin: string
    wide?: boolean
    bar?: boolean
    subtitles?: boolean
  } = $props()
  let item = $derived(library.series[0]?.current)
  let picture = $derived(
    item &&
      (cached(artwork.of(item)?.banner) || cached(artwork.of(item)?.poster) || item.sample?.banner),
  )
  let showFrame = $derived(item && !router.hidden(item) && (item.watched || item.position > 0))
  let current = $derived(item?.duration ? clock(item.position) : '08:14')
  let duration = $derived(item?.duration ? clock(item.duration) : '23:40')
</script>

<div
  class={['pv', skin, { wide }]}
  style:--scale={wide ? 0.72 : prefs.size / 100}
  style:--tint={prefs.accent}
  style:background-image={`url(${picture || demoArt.preview})`}
  aria-hidden="true"
>
  {#if item && showFrame}<div class="scene"><Still m={item} large /></div>{/if}
  {#if bar && !wide}<div class="pv-top">
      <ArrowLeft /><b>{item?.title || 'Candyplay'}</b>
      <small>{item ? tag(item) : t('settings.preview.title')}</small>
    </div>{/if}
  {#if subtitles && !wide}
    <div
      class={['pv-sub', { low: !bar }]}
      style:font-size={prefs.subtitleSize / 18 + 'cqw'}
      style:color={prefs.subtitleColor}
      style:--edge={prefs.subtitleBorder}
    >
      <span class={{ back: prefs.subtitleBack }}>
        {t('settings.preview.firstLine')}<br />{t('settings.preview.secondLine')}
      </span>
    </div>
  {/if}
  {#if bar}
    <div class="pv-bar">
      <div class="pv-line"><i style:width={item?.duration ? progress(item) + '%' : '34.8%'}></i></div>
      <div class="pv-row">
        <div><Volume2 />{current} <span>/ {duration}</span></div>
        <div class="pv-mid">
          <RotateCcw /><b><Pause fill="currentColor" stroke="none" /></b><RotateCw />
          {#if prefs.controls[0] === 'next'}<SkipForward />{/if}
        </div>
        <div class={{ tight: prefs.controls.length > 5 }}>
          <Captions />
          {#each prefs.controls as c, i}
            {#if c === 'next' && i}<SkipForward />
            {:else if c === 'full'}<Maximize />
            {:else if c === 'shot'}<Camera />
            {:else if c === 'list'}<ListVideo />
            {:else if c === 'float'}<PictureInPicture2 />
            {:else if c === 'speed'}{decimal(prefs.speed)}×
            {:else if c === 'smooth'}
              <em class={{ on: !prefs.smooth }}>{t('player.modes.original')}</em><em
                class={{ on: prefs.smooth }}
              >
                {#if prefs.smooth}<Moon />{/if}{t('player.modes.smooth')}
              </em>
            {/if}
          {/each}
          <Ellipsis />
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .pv {
    container-type: inline-size;
    aspect-ratio: 16/9;
    position: relative;
    overflow: hidden;
    border-radius: 0.75rem;
    background: #0c0a12 center 30% / cover;
    color: white;
    --bar-fg: white;
    --dark: var(--tint);
  }
  .scene {
    position: absolute;
    inset: 0;
  }
  .scene :global(.thumb.large) {
    width: 100%;
    height: 100%;
    border-radius: 0;
  }
  .pv-top b {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 72%;
  }
  .pv.wide {
    aspect-ratio: 3.2;
  }
  .pv :global(svg) {
    width: calc(2.9cqw * var(--scale));
    height: calc(2.9cqw * var(--scale));
    stroke-width: 1.8;
  }
  .pv-top {
    position: absolute;
    inset: 0 0 auto;
    padding: 2.6cqw 3cqw 5cqw;
    display: flex;
    align-items: center;
    gap: 1.6cqw;
    font-weight: 600;
    font-size: 2cqw;
    background: linear-gradient(#000c, transparent);
  }
  .pv-top small {
    color: inherit;
    font-size: 0.85em;
    opacity: 0.75;
    font-weight: 400;
  }
  .pv-sub {
    position: absolute;
    inset: auto 0 calc(12cqw * var(--scale) + 1cqw);
    text-align: center;
    font-weight: 600;
    line-height: 1.35;
    text-shadow:
      0.12em 0 0.06em var(--edge),
      -0.12em 0 0.06em var(--edge),
      0 0.12em 0.06em var(--edge),
      0 -0.12em 0.06em var(--edge),
      0.08em 0.08em 0.06em var(--edge),
      -0.08em -0.08em 0.06em var(--edge);
  }
  .pv-sub.low {
    bottom: 4cqw;
  }
  .pv-sub .back {
    background: #000a;
    text-shadow: none;
    padding: 0.1em 0.4em;
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
  }
  .pv-bar {
    position: absolute;
    inset: auto 0 0;
    padding: 6cqw 3cqw calc(1.6cqw * var(--scale));
    background: linear-gradient(transparent, #000d 48%);
    color: var(--bar-fg);
    font-size: calc(1.75cqw * var(--scale));
    font-weight: 600;
  }
  .pv-line {
    height: 0.4cqw;
    border-radius: 1cqw;
    background: color-mix(in srgb, var(--bar-fg) 55%, transparent);
    margin-bottom: calc(1.5cqw * var(--scale));
  }
  .pv-line i {
    position: relative;
    display: block;
    width: 34.8%;
    height: 100%;
    border-radius: inherit;
    background: var(--dark);
  }
  .pv-line i::after {
    content: '';
    position: absolute;
    right: -0.6cqw;
    top: 50%;
    width: 1.2cqw;
    height: 1.2cqw;
    border-radius: 50%;
    transform: translateY(-50%);
    background: var(--knob, var(--dark));
  }
  .pv-row {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
  }
  .pv-row > div {
    display: flex;
    align-items: center;
    gap: calc(1.4cqw * var(--scale));
  }
  .pv-row > div:last-child {
    justify-content: flex-end;
  }
  .pv-row span {
    opacity: 0.7;
    font-weight: 400;
    margin-left: calc(-0.8cqw * var(--scale));
  }
  .pv-mid {
    gap: calc(2.4cqw * var(--scale)) !important;
    padding: 0 1cqw;
  }
  .pv-mid b {
    display: grid;
    place-items: center;
    width: calc(4.4cqw * var(--scale));
    height: calc(4.4cqw * var(--scale));
    color: var(--dark);
  }
  em {
    font-style: normal;
    display: flex;
    align-items: center;
    gap: 0.4em;
    padding: 0.35em 0.7em;
    border-radius: 0.8cqw;
  }
  em + em {
    margin-left: calc(-1.2cqw * var(--scale));
  }
  em.on {
    background: var(--dark);
    color: var(--on, #17121a);
  }
  /* Con muchos botones, el reproductor también muestra solo el modo activo. */
  .tight em:not(.on) {
    display: none;
  }
  .tight em + em {
    margin-left: 0;
  }
  em :global(svg) {
    width: 1.2em;
    height: 1.2em;
  }
  .sakura .pv-bar,
  .candy .pv-bar,
  .manga .pv-bar {
    inset: auto 2.5cqw 1.8cqw;
    padding: calc(1.7cqw * var(--scale)) 3.4cqw calc(1cqw * var(--scale));
    border-radius: 4cqw;
  }
  .sakura {
    --bar-fg: #2a1f29;
    --dark: color-mix(in srgb, var(--tint) 40%, #9e0038);
    --on: white;
  }
  .sakura .pv-bar {
    background: #fff1f6f5;
  }
  .sakura .pv-line {
    background: #e3b5c6;
  }
  .candy .pv-bar {
    background: #2b1836f2;
  }
  .manga {
    --knob: #ffe03a;
  }
  .manga .pv-bar {
    border-radius: 1.4cqw;
    border: 0.4cqw solid #08030f;
    background:
      radial-gradient(circle, var(--tint) 0.18cqw, transparent 0.22cqw) 0.6cqw 0/0.9cqw 0.9cqw repeat-y,
      radial-gradient(circle, var(--tint) 0.18cqw, transparent 0.22cqw) calc(100% - 0.6cqw) 0/0.9cqw
        0.9cqw repeat-y,
      #1f0d38f2;
  }
  .sakura .pv-mid b,
  .candy .pv-mid b {
    border-radius: 50%;
    background: var(--dark);
    color: white;
  }
  .candy .pv-mid b {
    color: #2b1836;
  }
  .manga .pv-mid b {
    border-radius: 1cqw;
    background: #ffe03a;
    color: #17121a;
  }
  .sakura b :global(svg),
  .candy b :global(svg),
  .manga b :global(svg) {
    width: 60%;
    height: 60%;
  }
</style>
