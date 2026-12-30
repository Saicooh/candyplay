<script lang="ts">
  import { Star, X, GalleryHorizontalEnd } from '@lucide/svelte'
  import { playback } from '../commands/playback.svelte'
  import { t } from '../lib/i18n'
  import { seasonName } from '../lib/format'
  import { leave } from '../parts/motion'
  import { lists } from '../state/tracking.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { seasonCard } from '../discovery/local'
  import { seasonIds } from '../lib/activity'
  import { artwork } from '../state/artwork.svelte'

  let pending = $derived.by(() => {
    for (const list of lists) {
      for (const done of list.completed) {
        if (library.isHidden(done.title)) continue
        const m = library.visible
          .find((s) => s.title === done.title)
          ?.items.find((e) => e.season === done.season)
        if (m && seasonIds(artwork.of(m))[list.provider] === done.id) return m
      }
    }
  })
  let m = $derived(pending ?? playback.finished)
  let card = $derived(m && seasonCard(m))
  function dismiss() {
    const finished = m
    for (const list of lists)
      list.completed = list.completed.filter(
        (done) => done.title !== finished?.title || done.season !== finished?.season,
      )
    if (playback.finished?.title === finished?.title && playback.finished?.season === finished?.season)
      playback.finished = undefined
  }
</script>

{#if !playback.active && !library.sample && m && card && !library.isHidden(m.title) && !lists.some((l) => l.busy)}
  <div class="toast offer" role="status" out:leave>
    <span>{m.title} / {seasonName(m.season)}</span>
    {#if pending}
      <button
        class="btn primary"
        onclick={() => {
          dialogs.show('activity', { m })
          dismiss()
        }}><Star size={17} />{t('lists.rate')}</button
      >
    {/if}
    <button
      class="btn"
      onclick={() => {
        dialogs.show('anime', { anime: card })
        dismiss()
      }}><GalleryHorizontalEnd size={17} />{t('lists.nextUp')}</button
    >
    <button class="icon" aria-label={t('lists.skip')} title={t('lists.skip')} onclick={dismiss}
      ><X size={18} /></button
    >
  </div>
{/if}

<style>
  .offer {
    flex-wrap: wrap;
    justify-content: center;
  }
  span {
    max-width: 22rem;
    overflow-wrap: anywhere;
    font-weight: 600;
  }
  .offer .btn {
    font-size: 0.94rem;
    min-height: 2.4rem;
    padding-inline: 0.85rem;
  }
</style>
