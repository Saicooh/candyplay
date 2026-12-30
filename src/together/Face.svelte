<script lang="ts">
  import { UserRound } from '@lucide/svelte'
  import type { Card } from '../lib/rooms'
  import { room } from '../state/room.svelte'
  let { who, size = 2.5, faint = false }: { who: Card; size?: number; faint?: boolean } = $props()
  let letter = $derived([...who.name.trim()][0]?.toLocaleUpperCase())
  let photo = $derived(
    who.picture ? `data:image/jpeg;base64,${who.picture}` : who.photo && room.photos[who.photo],
  )
  let bright = $derived.by(() => {
    const [r, g, b] = [1, 3, 5].map((at) => parseInt(who.color.slice(at, at + 2), 16))
    return r * 0.3 + g * 0.59 + b * 0.11 > 125
  })
</script>

<span
  class={{ bright, faint }}
  style:--size="{size}rem"
  style:background={who.color || 'var(--muted)'}
  aria-hidden="true"
  >{#if photo}<img src={photo} alt="" draggable="false" />{:else if letter}{letter}{:else}<UserRound
    />{/if}</span
>

<style>
  span {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    color: white;
    font:
      600 calc(var(--size) * 0.46) / 1 Fredoka,
      'Segoe UI',
      sans-serif;
  }
  .bright {
    color: #201620;
  }
  .faint {
    filter: grayscale(0.75);
    opacity: 0.45;
  }
  img {
    width: 100%;
    height: 100%;
    border-radius: 50%;
    object-fit: cover;
  }
  span :global(svg) {
    width: 55%;
    height: 55%;
  }
</style>
