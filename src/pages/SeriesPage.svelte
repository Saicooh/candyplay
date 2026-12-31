<script lang="ts">
  import { tick } from 'svelte'
  import { ArrowLeft, ChevronRight, EyeOff, FolderOpen, ListFilter } from '@lucide/svelte'
  import { isExtra, mainRemaining, pagesFor, pick, type Shown, type Tags } from '../lib/episodeTags'
  import { guide, guideId, overrides } from '../state/episodeTags.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { identity, safeTotal, tintOf } from '../lib/artwork'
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
      : (episodes.find((m) => !m.watched && !m.omitted && !library.unavailable(m)) ??
          episodes[0] ??
          series.current),
  )
  let id = $derived(preferences.saved.episodeTags ? guideId(current) : undefined)
  let automatic = $state.raw<Tags>({})
  let tags: Tags = $derived(preferences.saved.episodeTags ? { ...automatic, ...overrides(current) } : {})
  let remaining = $derived(mainRemaining(episodes, tags))
  let key = $derived(identity(current))
  // The choice only applies to the season where it was made.
  let choice = $state.raw<{ key?: string; shown: Shown }>({ shown: 'all' })
  let hasExtras = $derived(episodes.some((m) => isExtra(tags[m.episode])))
  let shown = $derived(hasExtras && choice.key === key ? choice.shown : 'all')
  let filtered = $derived(shown !== 'all')
  let visible = $derived(pick(episodes, tags, shown))
  let featured = $derived(
    !filtered || visible.includes(current)
      ? current
      : (visible.find((m) => !m.watched && !library.unavailable(m)) ?? visible[0] ?? current),
  )
  async function show(shown: Shown) {
    choice = { key, shown }
    await tick()
    router.scrollToEpisode()
  }
  $effect(() => {
    if (id) return guide.watch(id, pagesFor(episodes, current.episode), (data) => (automatic = data))
    automatic = {}
  })
  let watched = $derived(visible.filter((m) => m.watched).length)
  let available = $derived(episodes.filter((m) => !library.unavailable(m)).length)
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
<div class="season">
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
  <div class="counts">
    <svg class="progress" viewBox="0 0 36 36" aria-hidden="true">
      <circle cx="18" cy="18" r="15" />
      {#if watched}
        <circle
          cx="18"
          cy="18"
          r="15"
          pathLength="100"
          stroke-dasharray="{(100 * watched) / progressTotal} 100"
          stroke-linecap="round"
          stroke="var(--pink-line, var(--pink))"
        />
      {/if}
    </svg>
    <div>
      {#if shown === 'main'}
        {t('series.mainRemaining', { n: remaining })}
      {:else if filtered}
        {t('series.remaining', { n: visible.length - watched })}
      {:else}
        {t('series.watched', { watched, total: total || episodes.length })}
      {/if}
      {#if preferences.saved.episodeTags && current.season && shown !== 'main'}
        <small>{t('series.mainRemaining', { n: remaining })}</small>
      {/if}
    </div>
  </div>
  {#if !filtered && current.season && available < (total || episodes.length)}
    <button
      class="availability"
      title={t('one.gaps')}
      onclick={() => dialogs.show('gaps', { m: current })}
    >
      <FolderOpen size={16} />{t('series.available', { n: available })}<ChevronRight size={15} />
    </button>
  {/if}
  {#if hasExtras}
    <div class={['filter', { filtered }]}>
      <ListFilter />
      <select
        aria-label={t('series.show')}
        title={t('series.showNote')}
        bind:value={() => shown, (value) => show(value)}
      >
        <option value="all">{t('series.allEpisodes')}</option>
        <option value="main">{t('series.onlyMain')}</option>
        <option value="extras">{t('series.onlyExtras')}</option>
      </select>
    </div>
  {/if}
  <label title={t('series.hideSpoilers')}>
    <EyeOff /><span>{t('series.hideSpoilers')}</span><input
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
    <button class="show-all" onclick={() => show('all')}>{t('series.showAll')}</button>
  {/each}
</div>

<style>
  .counts {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    font-size: 0.94rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .progress {
    width: 2rem;
    height: 2rem;
    fill: none;
    stroke: var(--line);
    stroke-width: 3.5;
    transform: rotate(-90deg);
  }
  .counts small {
    display: block;
    font-weight: 400;
    font-size: 0.88rem;
    color: var(--muted);
  }
  .availability {
    gap: 0.45rem;
    padding: 0.45rem 0.6rem 0.45rem 0.75rem;
    border-radius: 0.6rem;
    background: var(--active);
    color: var(--accent);
    font-size: 0.88rem;
    font-weight: 600;
    white-space: nowrap;
  }
  .availability:hover {
    background: color-mix(in srgb, var(--accent) 20%, var(--bg));
  }
  :global(.light) .availability {
    color: color-mix(in srgb, var(--accent) 65%, var(--fg));
  }
  .filter {
    display: flex;
    align-items: center;
    flex: none;
    gap: 0.4rem;
    color: var(--secondary);
  }
  .filter select {
    font-size: 1rem;
    font-weight: 500;
    color: inherit;
  }
  .filtered {
    color: var(--accent);
  }
  .show-all {
    grid-column: 1 / -1;
    padding: 2rem;
    color: var(--accent);
  }
  @media (max-width: 1200px) {
    .season {
      gap: 0.75rem;
    }
    .season input {
      margin-left: 0;
    }
    /* Only the icon and the arrow fit here. The open menu keeps its text. */
    .filter select {
      width: 1.7rem;
      padding: 0.55rem 0;
      gap: 0;
      font-size: 0;
    }
    .filter select::picker-icon {
      font-size: 1rem;
    }
    .filter option {
      font-size: 1rem;
    }
  }
  @media (max-width: 810px) {
    label span {
      position: absolute;
      clip-path: inset(50%);
      width: 1px;
      height: 1px;
      overflow: hidden;
    }
  }
  @media (max-width: 735px) {
    .season {
      gap: 0.45rem;
    }
    .progress {
      display: none;
    }
  }
</style>
