<script lang="ts">
  import { tick } from 'svelte'
  import { ArrowLeft, EyeOff, ListFilter } from '@lucide/svelte'
  import { pagesFor, type Tags } from '../lib/episodeTags'
  import { guide, guideId } from '../state/episodeTags'
  import { artwork } from '../state/artwork.svelte'
  import { safeTotal, tintOf } from '../lib/artwork'
  import { inspect } from '../commands/episodes'
  import { episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import Episode from '../parts/Episode.svelte'
  import Hero from '../parts/Hero.svelte'
  import Layouts from '../parts/Layouts.svelte'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  let { series }: { series: Series } = $props()
  let seasons = $derived([...new Set(series.items.map((m) => m.season))])
  let episodes = $derived(series.items.filter((m) => m.season === router.season))
  let current = $derived(
    series.current.season === router.season
      ? series.current
      : (episodes.find((m) => !m.watched && !library.unavailable(m)) ?? episodes[0] ?? series.current),
  )
  let id = $derived(guideId(current))
  let tags = $state.raw<Tags>({})
  let onlyMain = $state<number>()
  let main = $derived(episodes.filter((m) => !tags[m.episode]))
  let hasExtras = $derived(main.length < episodes.length)
  let filtered = $derived(hasExtras && onlyMain === id)
  let visible = $derived(filtered ? main : episodes)
  let featured = $derived(
    filtered && tags[current.episode]
      ? (main.find((m) => !m.watched && !library.unavailable(m)) ?? main[0] ?? current)
      : current,
  )
  $effect(() => {
    if (id) return guide.watch(id, pagesFor(episodes, current.episode), (data) => (tags = data))
    tags = {}
  })
  let watched = $derived(visible.filter((m) => m.watched).length)
  let available = $derived(episodes.filter((m) => !m.missing).length)
  let manual = $derived(library.totalOf(series.title, router.season))
  let total = $derived(
    safeTotal(manual, episodes.length ? artwork.of(episodes[0])?.episodes : null, episodes),
  )
  let beyond = $derived(total ? episodes.find((m) => m.episode > total) : undefined)
  let catalogTotal = $derived(artwork.of(current)?.episodes ?? 0)
  let overflow = $derived(catalogTotal > 0 && episodes.some((m) => m.episode > catalogTotal))
  let progressTotal = $derived(filtered ? visible.length : Math.max(total, episodes.length))
  let from = $derived(
    router.query ? t('places.results') : t(`places.${router.view === 'library' ? 'mine' : router.view}`),
  )
  $effect(() => {
    inspect(featured)
  })
</script>

<button class="back" onclick={() => router.back()}><ArrowLeft />{from}</button>
<Hero s={series} {featured} compact />
<div class={['season', { tagged: hasExtras }]}>
  <select
    bind:value={router.season}
    aria-label={t('fields.season')}
    onchange={async () => {
      await tick()
      router.scrollToEpisode(true)
    }}
  >
    {#each seasons as s}<option value={s}>{seasonName(s)}</option>{/each}
  </select>
  <span>
    {#if filtered}
      {t('series.remaining', { n: visible.length - watched })}
    {:else}
      {t('series.watched', { watched, total: total || episodes.length })}
    {/if}
    {#if !filtered && total && available < total}
      <span class="availability">{t('series.available', { n: available })}</span>
    {/if}
  </span>
  <div class="bar">
    <i style:width={(100 * watched) / Math.max(progressTotal, 1) + '%'}></i>
  </div>
  {#if hasExtras}
    <button
      class="filter"
      title={t('series.hideExtras')}
      aria-label={t('series.onlyMain')}
      aria-pressed={filtered}
      onclick={async () => {
        onlyMain = filtered ? undefined : id
        await tick()
        router.scrollToEpisode()
      }}
    >
      <ListFilter /><span>{t('series.onlyMain')}</span>
    </button>
  {/if}
  <label>
    <EyeOff />{t('series.hideSpoilers')}<input
      type="checkbox"
      role="switch"
      bind:checked={preferences.saved.spoilers}
      onchange={() => {
        // A search can leave the settings draft open in the background.
        if (preferences.draft) preferences.draft.spoilers = preferences.saved.spoilers
      }}
    />
  </label>
  <Layouts listing={router.slim} choose={router.layEpisodes} />
</div>
{#if beyond}
  <p class="suggestion">
    {t('series.beyond', { episode: episodeName(beyond), total })}
    <button class="btn outline" onclick={() => dialogs.show('edit', { m: beyond })}>
      {t('series.renumber')}
    </button>
  </p>
{/if}
{#if overflow && current.season && artwork.of(current)?.linkedId && preferences.saved.metadata}
  <p class="suggestion">
    {t('dialogs.parts.suggest')}
    <button class="btn outline" onclick={() => dialogs.show('parts', { m: current })}
      >{t('dialogs.parts.title')}</button
    >
  </p>
{/if}
<div
  class={['episodes', { slim: router.slim }]}
  style:--art-color={tintOf(featured.title, artwork.of(featured)?.color)}
  onscroll={menu.close}
>
  {#each visible as m (m.id)}
    <Episode {m} tag={tags[m.episode]} now={m.id === featured.id} slim={router.slim} />
  {:else}
    <button class="show-all" onclick={() => (onlyMain = undefined)}>{t('series.showAll')}</button>
  {/each}
</div>

<style>
  .filter {
    flex: none;
    padding: 0.55rem 0.7rem;
    color: var(--secondary);
  }
  .filter:hover {
    background: var(--hover);
  }
  .filter[aria-pressed='true'] {
    background: var(--active);
    color: var(--accent);
  }
  .show-all {
    grid-column: 1 / -1;
    padding: 2rem;
    color: var(--accent);
  }
  @media (max-width: 1150px) {
    .tagged .bar {
      display: none;
    }
  }
  @media (max-width: 980px) {
    .filter span {
      display: none;
    }
  }
  @media (max-width: 900px) {
    .tagged {
      gap: 0.55rem;
    }
  }
</style>
