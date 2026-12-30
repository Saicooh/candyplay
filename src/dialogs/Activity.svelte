<script lang="ts">
  import { untrack } from 'svelte'
  import { t } from '../lib/i18n'
  import { seasonCard } from '../discovery/local'
  import { GalleryHorizontalEnd } from '@lucide/svelte'
  import { seasonName } from '../lib/format'
  import { cardIds, seasonIds, type Lookup } from '../lib/activity'
  import { load } from '../discovery/api'
  import { nameOf, type Card } from '../discovery/anime'
  import { identity } from '../lib/artwork'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { trackers } from '../state/tracking.svelte'
  import ListActivity from '../parts/ListActivity.svelte'

  const card = dialogs.anime
  let resolved = $state.raw<Card>()
  let m = $derived(dialogs.media)
  let review = $derived(dialogs.review)
  let info = $derived(m && artwork.of(m))
  let more = $derived(card ?? (m && seasonCard(m)))
  let busy = $state(false)
  let error = $state('')
  let lookup: Lookup = $derived({
    busy: busy || (!!m && artwork.matching === identity(m)),
    error,
    retry: find,
  })

  async function find() {
    if (busy) return
    busy = true
    error = ''
    try {
      if (card && typeof card.id === 'string' && card.idMal) {
        const data = await load('detail', { idMal: card.idMal }, new AbortController().signal)
        resolved = data.Media ?? undefined
      } else if (m) await artwork.refreshMalId(m)
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  $effect(() => {
    if (!review && (card ? trackers.anilist.user : trackers.mal.user)) untrack(() => void find())
  })
</script>

{#if review}
  <p class="crumbs">{review.title}{review.season ? ' / ' + seasonName(review.season) : ''}</p>
  <ListActivity ids={review.ids} {lookup} review={review.undo ? 'undo' : 'score'} />
{:else if card}
  <p class="crumbs">{nameOf(card)}</p>
  <ListActivity ids={cardIds(card, resolved)} {lookup} />
{:else if m}
  <p class="crumbs">{m.title} / {seasonName(m.season)}</p>
  <ListActivity ids={seasonIds(info)} media={m} {lookup} />
{/if}
{#if more}
  <button class="btn plain related" onclick={() => dialogs.show('anime', { anime: more })}
    ><GalleryHorizontalEnd size={18} />{t('lists.discover')}</button
  >
{/if}

<style>
  .related {
    margin-top: 1rem;
  }
</style>
