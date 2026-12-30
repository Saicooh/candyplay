<script lang="ts">
  import { EyeOff } from '@lucide/svelte'
  import Artwork from './Artwork.svelte'
  import { fadeImage } from './fadeImage'
  import type { Media } from '../lib/types'
  import { frameAllowed } from '../lib/artwork'
  import { frameFor } from '../state/artwork.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  let { m, hidden = false, large = false }: { m: Media; hidden?: boolean; large?: boolean } = $props()
  let target: HTMLDivElement
  let visible = $state(false)
  let url = $state('')
  let source = $derived(url || m.sample?.frame)
  $effect(() => {
    const watcher = new IntersectionObserver(
      (entries) => {
        visible = entries.some((entry) => entry.isIntersecting)
      },
      { rootMargin: '120px' },
    )
    watcher.observe(target)
    return () => watcher.disconnect()
  })
  $effect(() => {
    const item = m,
      mode = preferences.saved.thumbs,
      scan = library.scans
    const reveal =
      !preferences.saved.spoilers || router.revealed.includes(item.id) || library.passed(item)
    url = ''
    if (
      !visible ||
      hidden ||
      library.unavailable(item) ||
      !frameAllowed(item, mode, preferences.saved.spoilers, reveal)
    )
      return
    let alive = true
    frameFor(item, mode, reveal, scan, () => alive).then((value) => {
      if (alive) url = value
    })
    return () => {
      alive = false
    }
  })
</script>

<div class={['thumb', { large }]} bind:this={target}>
  {#if hidden}<EyeOff />
  {:else if source}<img src={source} {@attach fadeImage(source)} alt="" onerror={() => (url = '')} />
  {:else if visible}<Artwork item={m} />{/if}
</div>
