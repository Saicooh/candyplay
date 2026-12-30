<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { ArrowRight } from '@lucide/svelte'
  import { load } from '../discovery/api'
  import { t } from '../lib/i18n'
  import { seasonName } from '../lib/format'
  import type { Snapshot } from '../lib/types'
  import { suggestParts, type Part } from '../lib/parts'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { remapLabels } from '../state/episodeTags.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  const media = dialogs.media!
  const { title, season } = media
  const linked = artwork.of(media)?.linkedId
  const series = library.ownerOf(media)!
  const items = series.items.filter((m) => m.season === season)
  const files = items.flatMap((m) => m.variants ?? [m]).map((m) => [m.id, m.episode])
  let parts = $state.raw<Part[]>([])
  let loading = $state(true)
  let saving = $state(false)
  let error = $state('')
  onMount(() => {
    const controller = new AbortController()
    async function compare() {
      if (!linked) return
      parts = await suggestParts(
        items,
        linked,
        async (id) => (await load('detail', { id }, controller.signal)).Media,
      )
      if (parts.some((p) => p.season !== season && series.items.some((m) => m.season === p.season))) {
        error = t('dialogs.parts.occupied')
      }
    }
    compare()
      .catch((e) => (error = String(e)))
      .finally(() => (loading = false))
    return () => controller.abort()
  })
  async function apply() {
    saving = true
    try {
      const data = await invoke<Snapshot>('apply_parts', {
        plan: { title, season, linked, files, parts },
      })
      await artwork.reloadParts().catch(() => {})
      remapLabels(library.own.items, data.items)
      library.receive(data)
      if (router.selected === title)
        router.season =
          parts.find((p) => media.episode >= p.start && media.episode <= p.end)?.season ?? season
      if (dialogs.name === 'parts') dialogs.close()
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }
</script>

<p>{title} / {seasonName(season)}</p>
{#if loading}
  <p role="status">{t('dialogs.parts.loading')}</p>
{:else if error}
  <p role="alert">{error}</p>
{:else if !parts.length}
  <p>{t(linked ? 'dialogs.parts.none' : 'dialogs.parts.unlinked')}</p>
{:else}
  <p>{t('dialogs.parts.preview')}</p>
  {#each parts as part}
    {const numbers = $derived(items
      .filter((m) => m.episode >= part.start && m.episode <= part.end)
      .map((m) => m.episode))}
    <div class="part">
      <strong>{part.title}</strong>
      <span
        >{numbers[0]}–{numbers.at(-1)}<ArrowRight size={16} />{seasonName(part.season)} / {numbers[0] -
          part.start +
          1}–{numbers.at(-1)! - part.start + 1}</span
      >
    </div>
  {/each}
{/if}
<div class="actions end">
  <button class="btn plain" disabled={saving} onclick={dialogs.close}>{t('common.cancel')}</button>
  {#if parts.length && !error}
    <button class="btn primary" disabled={saving} onclick={apply}
      >{t(saving ? 'notices.saving' : 'dialogs.parts.apply')}</button
    >
  {:else if !loading}
    <button class="btn" onclick={() => dialogs.show('match', { m: media })}
      >{t('dialogs.match.title')}</button
    >
    <button class="btn primary" onclick={() => dialogs.show('edit', { m: media })}
      >{t('series.renumber')}</button
    >
  {/if}
</div>

<style>
  .part {
    display: grid;
    gap: 0.4rem;
    margin-block: 0.65rem;
    padding: 0.8rem 1rem;
    border-radius: 0.65rem;
    background: var(--control);
  }
  .part span {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    color: var(--secondary);
  }
  [role='alert'] {
    color: var(--alert);
  }
  .actions {
    flex-wrap: wrap;
  }
</style>
