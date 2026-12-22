<script lang="ts" module>
  /** Imágenes que no existen. Evita pedirlas otra vez cada vez que se dibuja la lista. */
  const absent = new Set<string>()
</script>

<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { artKey } from '../lib/titles'
  import type { Media } from '../lib/types'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  let { item, hero = false, light = false }: { item: Media; hero?: boolean; light?: boolean } = $props()
  let chosen = $derived(item.id > 0 ? library.coverOf(item.title) : undefined)
  let code = $derived(chosen ? undefined : artKey(item.title))
  let image = $derived(code === 'art3' && hero && light ? 'art4' : code)
  /** La portada elegida, o la que haya junto a los archivos. */
  let source = $derived(
    !native || image || item.id < 0 || (item.missing && !chosen)
      ? ''
      : convertFileSrc(String(item.id), 'cover') + '?v=' + (chosen ?? library.scans),
  )
  let failed = $state('')
  const positions: Record<string, number> = {
    art3: 74,
    m1: 45,
    m2: 95,
    m8: 50,
    m4: 88,
    m3: 91,
    m10: 69,
    m6: 86,
    m7: 4,
    m9: 34,
    m5: 45,
    m14: 93,
  }
</script>

{#if image}
  <img
    class={[{ feature: hero, frieren: code === 'art3' }]}
    src={'/art/' + image + '.jpg'}
    alt=""
    style:--focus={positions[code!] + '%'}
    draggable="false"
    loading={hero ? 'eager' : 'lazy'}
  />
{:else if source && source !== failed && !absent.has(source)}
  <img
    class={[{ feature: hero }]}
    src={source}
    alt=""
    draggable="false"
    decoding="async"
    loading={hero ? 'eager' : 'lazy'}
    onerror={() => {
      absent.add(source)
      failed = source
    }}
  />
{:else if !hero}
  <span class="no-art" style:--hue={(item.title.charCodeAt(0) * 31 + item.title.length * 23) % 360}>
    <img alt="" src="/candy.svg" />{item.title}
  </span>
{/if}
