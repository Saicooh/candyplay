<script lang="ts">
  import { untrack } from 'svelte'
  import { seasonName } from '../lib/format'
  import { seasonIds, type Lookup } from '../lib/activity'
  import { identity } from '../lib/artwork'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { trackers } from '../state/tracking.svelte'
  import ListActivity from '../parts/ListActivity.svelte'

  let m = $derived(dialogs.media)
  let review = $derived(dialogs.review)
  let info = $derived(m && artwork.of(m))
  let busy = $state(false)
  let error = $state('')
  let lookup: Lookup = $derived({
    busy: busy || (!!m && artwork.matching === identity(m)),
    error,
    retry: find,
  })

  async function find() {
    if (!m || busy) return
    busy = true
    error = ''
    try {
      await artwork.refreshMalId(m)
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  $effect(() => {
    if (m && trackers.mal.user) untrack(() => void find())
  })
</script>

{#if review}
  <p class="crumbs">{review.title} / {seasonName(review.season)}</p>
  <ListActivity ids={review.ids} {lookup} review={review.undo ? 'undo' : 'score'} />
{:else if m}
  <p class="crumbs">{m.title} / {seasonName(m.season)}</p>
  <ListActivity ids={seasonIds(info)} media={m} {lookup} />
{/if}
