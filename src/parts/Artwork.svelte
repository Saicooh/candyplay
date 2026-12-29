<script lang="ts" module>
  const absent = new Set<string>()
</script>

<script lang="ts">
  import { hueOf, frameAllowed } from '../lib/artwork'
  import { fadeImage } from './fadeImage'
  import type { Media } from '../lib/types'
  import { artwork, asset, cached, frameFor } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  let {
    item,
    hero = false,
    light = false,
    role = 'poster',
  }: { item: Media; hero?: boolean; light?: boolean; role?: 'poster' | 'logo' } = $props()
  let meta = $derived(artwork.of(item))
  let chosen = $derived(library.coverOf(item.title))
  let local = $derived(native && item.id > 0 && !library.unavailable(item))
  let sample = $derived(item.sample)
  const url = (prefix = '') => asset(prefix + item.id) + '?v=' + (chosen ?? library.scans)
  let failed = $state<string[]>([])
  let fallback = $state<{ id: number; url: string }>()
  let frame = $derived(fallback?.id === item.id ? fallback.url : '')
  let landscape = $state(false)
  let empty: HTMLSpanElement | undefined = $state()
  let inView = $state(false)
  $effect(() => {
    if (!empty) return
    const ob = new IntersectionObserver(
      (rows) => {
        inView = rows.some((row) => row.isIntersecting)
      },
      { rootMargin: '100px' },
    )
    ob.observe(empty)
    return () => ob.disconnect()
  })
  let poster = $derived([sample?.poster, (local || chosen) && native ? url() : '', cached(meta?.poster)])
  let sources = $derived(
    role === 'logo'
      ? [sample?.logo, local ? url('logo/') : '', cached(meta?.logo)]
      : hero
        ? [
            light ? sample?.day : sample?.banner,
            local ? url('banner/') : '',
            cached(meta?.banner),
            ...poster,
          ]
        : poster,
  )
  let image = $derived(sources.find((src) => !!src && !failed.includes(src) && !absent.has(src)))
  let portrait = $derived(!!image && hero && poster.includes(image) && !landscape)
  let display = $derived(image || (role !== 'logo' && frame))
  let hue = $derived(hueOf(item.title))
  function missing(src: string) {
    absent.add(src)
    if (absent.size > 600) absent.clear()
    failed = [...failed, src]
    if (src === frame) fallback = undefined
  }
  $effect(() => {
    const m = item,
      mode = preferences.saved.thumbs,
      scan = library.scans
    if (!local || image || role === 'logo' || !frameAllowed(m, mode, true, false)) {
      fallback = undefined
      return
    }
    if (!hero && !inView) return
    let alive = true
    frameFor(m, mode, false, scan, () => alive).then((f) => {
      if (alive && !absent.has(f)) fallback = { id: m.id, url: f }
    })
    return () => {
      alive = false
    }
  })
</script>

{#if display}
  <img
    class={{ feature: hero, portrait, 'show-logo': role === 'logo', 'frame-art': !image }}
    onload={(e) => {
      const img = e.currentTarget as HTMLImageElement
      landscape = img.naturalWidth > img.naturalHeight
    }}
    src={display}
    {@attach fadeImage(display)}
    alt={role === 'logo' ? item.title : ''}
    draggable="false"
    decoding="async"
    loading={hero || role === 'logo' ? 'eager' : 'lazy'}
    onerror={(e) => missing(e.currentTarget.getAttribute('src')!)}
  />
{:else if role !== 'logo'}
  <span
    bind:this={empty}
    aria-hidden="true"
    class={hero ? 'feature sky' : 'no-art sky'}
    style:--hue={hue}
  >
    <span class="moon"></span>
    <span class="ridge"></span>
    {#if !hero}<strong>{item.title}</strong>{/if}
  </span>
{/if}
