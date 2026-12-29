<script lang="ts">
  import { tick } from 'svelte'
  import { ArrowLeft, EyeOff } from '@lucide/svelte'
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
  let beyond = $derived(total ? episodes.find((m) => m.episode > total) : undefined)
  let from = $derived(
    router.query
      ? t('places.results')
      : t(`places.${router.view === 'library' ? 'mine' : router.view}`),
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
<div
  class={['episodes', { slim: router.slim }]}
  style:--art-color={tintOf(featured.title, artwork.of(featured)?.color)}
  onscroll={menu.close}
>
  {#each episodes as m (m.id)}<Episode {m} now={m.id === featured.id} slim={router.slim} />{/each}
</div>
