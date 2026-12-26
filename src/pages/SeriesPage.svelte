<script lang="ts">
  import { tick } from 'svelte'
  import { ArrowLeft, EyeOff } from '@lucide/svelte'
  import { artwork } from '../state/artwork.svelte'
  import { safeTotal } from '../lib/artwork'
  import { inspect } from '../commands/episodes'
  import { episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Series } from '../lib/types'
  import EpisodeRow from '../parts/EpisodeRow.svelte'
  import Hero from '../parts/Hero.svelte'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  let { series }: { series: Series } = $props()
  let seasons = $derived([...new Set(series.items.map((m) => m.season))])
  let episodes = $derived(series.items.filter((m) => m.season === router.season))
  let featured = $derived(
    series.current.season === router.season
      ? series.current
      : (episodes.find((m) => !m.watched && !library.unavailable(m)) ?? episodes[0] ?? series.current),
  )
  let watched = $derived(episodes.filter((m) => m.watched).length)
  let manual = $derived(library.totalOf(series.title, router.season))
  let total = $derived(
    safeTotal(manual, episodes.length ? artwork.of(episodes[0])?.episodes : null, episodes),
  )
  /** El primer episodio que cuenta desde el principio de la serie y no de la temporada. */
  let beyond = $derived(total ? episodes.find((m) => m.episode > total) : undefined)
  let from = $derived(
    router.query
      ? t('places.results')
      : t(`places.${router.view === 'home' || router.view === 'history' ? router.view : 'mine'}`),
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
  <span>
    {t('series.watched', { watched, total: total || episodes.length })}
    {#if total && episodes.filter((m) => !m.missing).length < total}
      <span class="availability"
        >  ·  {t('series.available', {
          n: episodes.filter((m) => !m.missing).length,
        })}</span
      >
    {/if}
  </span>
  <div class="bar">
    <i style:width={(100 * watched) / Math.max(total, episodes.length, 1) + '%'}></i>
  </div>
  <label>
    <EyeOff />{t('series.hideSpoilers')}<input
      type="checkbox"
      role="switch"
      bind:checked={preferences.saved.spoilers}
      onchange={() => {
        // Ajustes puede seguir abierto debajo de una búsqueda.
        if (preferences.draft) preferences.draft.spoilers = preferences.saved.spoilers
      }}
    />
  </label>
</div>
{#if beyond}
  <p class="suggestion">
    {t('series.beyond', { episode: episodeName(beyond), total })}
    <button class="btn outline" onclick={() => dialogs.show('edit', { m: beyond })}>
      {t('series.renumber')}
    </button>
  </p>
{/if}
<div class="episodes" onscroll={menu.close}>
  {#each episodes as m (m.id)}<EpisodeRow {m} now={m.id === featured.id} />{/each}
</div>
