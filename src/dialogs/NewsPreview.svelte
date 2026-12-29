<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { Undo2 } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { discovery } from '../discovery/state.svelte'
  import { artKey, example, names } from '../lib/example'
  import { tag } from '../lib/format'
  import { t } from '../lib/i18n'
  import { combine, type Entry } from '../lib/lists'
  import { edition, type Highlight } from '../lib/news'
  import { group } from '../lib/series'
  import type { AutoCopy } from '../lib/types'
  import AccountItem from '../parts/AccountItem.svelte'
  import Artwork from '../parts/Artwork.svelte'
  import CopyList from '../parts/CopyList.svelte'
  import Wheel from '../parts/Wheel.svelte'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { lists } from '../state/tracking.svelte'
  let { name }: { name: Highlight } = $props()

  // Show the viewer's own series and accounts, or the sample ones until there are enough.
  const samples = group(example().items, [], () => true)
  let series = $derived((library.visible.length > 3 ? library.visible : samples).slice(0, 8))
  let latest = $derived(series[0].current)

  const progress = [7, 4, 9, 3]
  const entries = names.slice(0, 4).map((title, i): Entry => ({
    id: -1 - i,
    malId: null,
    title,
    english: null,
    native: null,
    year: null,
    cover: `/art/${artKey(title)}.avif`,
    thumbnail: null,
    format: 'TV',
    minutes: 24,
    total: 10,
    status: 'watching',
    progress: progress[i],
    score: 9 - (i % 3),
    updated: '',
  }))
  let rows = $derived.by(() => {
    const own = combine(lists.filter((l) => l.accountId)).filter(
      ({ card, accounts }) =>
        discovery.visible(card) &&
        card.coverImage.extraLarge &&
        accounts.some((a) => a.entry.status === 'watching'),
    )
    return own.length > 3
      ? own.slice(0, 4)
      : combine([{ provider: 'anilist', entries, scale: 'POINT_10' }])
  })

  const day = 86_400_000
  let copies = $state.raw<AutoCopy[]>(
    [0, 1, 2].map((n) => ({
      name: String(n),
      created: Date.now() - n * day,
      update: !n,
      version: edition,
      episodes: 120,
      watched: 64 - n * 3,
    })),
  )
  onMount(async () => {
    if (!native || name !== 'copies') return
    const own = await invoke<AutoCopy[]>('copies').catch(() => [])
    if (own.length > 2) copies = own.slice(0, 3)
  })
</script>

{#if name === 'lists'}
  <div class="accounts">
    {#each rows as row (row.card.id)}<AccountItem {row} listing={false} />{/each}
  </div>
{:else if name === 'roulette'}
  <div class="wheel"><Wheel options={series.map((s) => s.current)} /></div>
{:else if name === 'sync'}
  <div class="video" style:--sent={preferences.saved.syncPercent + '%'}>
    <Artwork item={latest} hero light={preferences.light} />
    <div class="sent">
      <span class="grow">
        <strong>{latest.title}</strong>
        <small>{t('tracking.sent', { episode: tag(latest), service: 'AniList' })}</small>
      </span>
      <span class="undo"><Undo2 size={16} />{t('tracking.undo')}</span>
    </div>
    <div class="track">
      <i></i><b>{t('settings.percent', { n: preferences.saved.syncPercent })}</b>
    </div>
  </div>
{:else}
  <div class="copies"><CopyList {copies} onpick={() => {}} /></div>
{/if}

<style>
  .accounts {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 1.1rem;
    padding: 1.4rem;
  }
  /* Keep each account's progress inside short previews. */
  .accounts :global(.poster) {
    width: 100%;
    height: min(11.5rem, 22dvh);
    aspect-ratio: auto;
  }
  .wheel {
    /* Leave room for the pointer above the rim. */
    height: 100%;
    aspect-ratio: 1;
    margin-inline: auto;
    padding: 1.5rem 0.7rem 0.6rem 1rem;
  }
  .video {
    position: absolute;
    inset: 0;
    background: #101014;
  }
  .video > :global(.feature) {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 30%;
  }
  .video::after {
    content: '';
    position: absolute;
    inset: 40% 0 0;
    background: linear-gradient(transparent, #000c);
  }
  .sent,
  .track {
    position: absolute;
    z-index: 1;
    left: 1.6rem;
    right: 1.6rem;
  }
  .sent {
    bottom: 4.6rem;
    display: flex;
    align-items: center;
    gap: 1rem;
    max-width: 26rem;
    margin-inline: auto;
    padding: 0.8rem 1.1rem;
    border: 1px solid var(--line);
    border-radius: 0.9rem;
    background: var(--panel);
    box-shadow: 0 0.6rem 2rem #0006;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .sent strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sent small {
    color: var(--secondary);
  }
  .undo {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    font-weight: 600;
    color: var(--accent);
  }
  .track {
    bottom: 2.4rem;
    height: 0.35rem;
    border-radius: 1rem;
    background: #ffffff50;
  }
  .track i {
    display: block;
    width: var(--sent);
    height: 100%;
    border-radius: inherit;
    background: var(--pink);
  }
  .track b {
    position: absolute;
    left: var(--sent);
    top: 0.7rem;
    transform: translateX(-50%);
    color: white;
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
  }
  .copies {
    padding: 0.8rem 1.8rem;
  }
  @media (prefers-reduced-motion: no-preference) {
    .wheel :global(.wheel) {
      animation: turn 3.2s cubic-bezier(0.14, 0.66, 0.14, 1) backwards;
    }
    .track i {
      animation: fill 1.6s ease-out backwards;
    }
    .track b,
    .sent {
      animation: show 0.3s ease-out 1.5s backwards;
    }
  }
  @keyframes turn {
    from {
      transform: rotate(-540deg);
    }
  }
  @keyframes fill {
    from {
      width: 0;
    }
  }
  @keyframes show {
    from {
      opacity: 0;
    }
  }
  @media (max-width: 760px) {
    .accounts :global(.poster) {
      height: min(9rem, 14dvh);
    }
    .accounts {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .accounts > :global(:nth-child(4)) {
      display: none;
    }
  }
</style>
