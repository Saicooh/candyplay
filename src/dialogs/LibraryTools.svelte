<script lang="ts">
  import {
    Files,
    Play,
    RefreshCw,
    Search,
    FileQuestion,
    FolderX,
    Disc3,
    CheckCheck,
  } from '@lucide/svelte'
  import { library } from '../state/library.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import { t } from '../lib/i18n'
  import { missingEpisodes } from '../lib/collection'
  import { episodeTitle, place, basename } from '../lib/format'
  import { seasonIds } from '../lib/activity'
  import { aired } from '../lib/continuations'
  import { linkedCards } from '../discovery/links'
  import { Resource } from '../discovery/state.svelte'
  import { playOrLocate } from '../commands/playback.svelte'
  import { refresh } from '../commands/folders.svelte'
  import { locate } from '../commands/episodes'
  import type { Media } from '../lib/types'

  const tabs = ['gaps', 'extras', 'review'] as const
  let tab = $state<(typeof tabs)[number]>(dialogs.name === 'extras' ? 'extras' : 'gaps')
  let search = $state(dialogs.media?.title ?? '')
  const match = (m: Media) => m.title.toLowerCase().includes(search.trim().toLowerCase())
  let episodes = $derived(library.visible.flatMap((s) => s.items))
  let extras = $derived(episodes.filter((m) => !m.season && match(m)))
  const key = library.sample ? 'demoConfirmedVersions' : 'confirmedVersions'
  const signature = (m: Media) => JSON.stringify(m.variants?.map((v) => [v.id, v.path]))
  function read() {
    try {
      const data = JSON.parse(localStorage.getItem(key) ?? '[]')
      if (Array.isArray(data)) return data as string[]
    } catch {}
    return []
  }
  let confirmed = $state.raw(read())
  let all = $state(false)
  let groups = $derived(
    episodes.filter((m) => m.variants && match(m) && (all || !confirmed.includes(signature(m)))),
  )
  function confirm(m: Media) {
    const entry = signature(m)
    const next = confirmed.includes(entry) ? confirmed.filter((v) => v !== entry) : [...confirmed, entry]
    try {
      localStorage.setItem(key, JSON.stringify(next))
      confirmed = next
    } catch (e) {
      notices.fail(e)
    }
  }
  const idOf = (m: Media) => seasonIds(artwork.of(m)).anilist
  const linked = new Resource((signal) => {
    if (tab !== 'gaps' || library.sample || !preferences.saved.metadata) return
    const ids = episodes.flatMap((m) => (m.season && idOf(m) ? [idOf(m)!] : []))
    if (ids.length) return linkedCards(ids, signal, false)
  })
  let totals = $derived(new Map(linked.data?.map((c) => [c.id, aired(c, Date.now())])))
  function knownEnd(m: Media) {
    const manual = library.totalOf(m.title, m.season)
    if (manual) return manual
    const airedTotal = totals.get(idOf(m) ?? 0)
    if (airedTotal != null) return airedTotal
    // Keep the season that opened this dialog usable offline.
    const selected = dialogs.media
    return selected?.title === m.title && selected.season === m.season ? library.seasonEnd(m) : 0
  }
  let gaps = $derived(
    missingEpisodes(library.visible, library.offline, knownEnd).filter((g) => match(g.item)),
  )
  function update(m: Media) {
    if (m.folder !== null) {
      void refresh(m.folder)
    } else {
      dialogs.close()
      router.go('folders')
    }
  }
</script>

<div class="tabs">
  {#each tabs as id}<button
      class={{ active: tab === id }}
      aria-pressed={tab === id}
      onclick={() => (tab = id)}>{t(`one.${id}`)}</button
    >{/each}
</div>
<input class="search" aria-label={t('one.search')} placeholder={t('one.search')} bind:value={search} />
{#if tab === 'gaps'}
  {#if linked.error}<p>
      {t('one.partial')} <button class="btn plain" onclick={linked.retry}>{t('one.retry')}</button>
    </p>{/if}
  {#if linked.busy}<p role="status">{t('one.checking')}</p>{/if}
  {#each gaps as g}
    <article>
      {#if g.reason === 'offline'}<FolderX />{:else}<FileQuestion />{/if}
      <div class="grow">
        <h3>{g.item.title}</h3>
        <p>
          {place({ ...g.item, episode: g.from })}{g.from === g.to ? '' : ' – ' + g.to} · {t(
            `one.${g.reason}`,
          )}
        </p>
      </div>
      {#if g.reason === 'lost'}<button class="btn plain" onclick={() => locate(g.item)}
          ><Search />{t('one.locate')}</button
        >
      {:else}<button class="btn plain" disabled={!!notices.busy} onclick={() => update(g.item)}
          ><RefreshCw />{g.reason === 'offline'
            ? t('one.retry')
            : g.item.folder === null
              ? t('places.folders')
              : t('one.refresh')}</button
        >{/if}
    </article>
  {:else}{#if !linked.busy}<p>{t('one.noGaps')}</p>{/if}{/each}
{:else if tab === 'extras'}
  {#each extras as m}
    <article>
      <Disc3 />
      <div class="grow">
        <h3>{episodeTitle(m)}</h3>
        <p title={m.path}>{basename(m.path)}</p>
      </div>
      <button class="btn plain" onclick={() => playOrLocate(m)}
        >{#if library.unavailable(m)}<Search />{t('one.locate')}{:else}<Play />{t(
            'actions.play',
          )}{/if}</button
      >
    </article>
  {:else}<p>{t('one.noExtras')}</p>{/each}
{:else}
  <p>{t('one.reviewHint')}</p>
  <label><input type="checkbox" bind:checked={all} />{t('one.include')}</label>
  {#each groups as m}
    <article>
      <Files />
      <h3 class="grow">{episodeTitle(m)}</h3>
      <button class="btn plain" onclick={() => confirm(m)}
        ><CheckCheck />{confirmed.includes(signature(m)) ? t('one.reopen') : t('one.versions')}</button
      >
    </article>
    {#each m.variants ?? [] as v}
      <div class="file">
        <p class="grow">{v.path}</p>
        <button class="btn plain" onclick={() => dialogs.show('edit', { m: v })}
          >{t('one.separate')}</button
        >
      </div>
    {/each}
  {:else}<p>{t('one.noReview')}</p>{/each}
{/if}

<style>
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    margin: 0.6rem 0;
  }
  .search {
    width: 100%;
    margin: 0.5rem 0 1rem;
  }
  article,
  .file,
  label {
    display: flex;
    gap: 0.8rem;
    align-items: center;
  }
  article {
    border-top: 1px solid var(--line);
    padding: 0.85rem 0;
  }
  .file {
    padding: 0.3rem 0 0.65rem 1rem;
  }
  label {
    margin: 0.65rem 0;
  }
  .grow {
    min-width: 0;
    flex: 1;
    overflow-wrap: anywhere;
  }
  article :global(svg) {
    color: var(--accent);
    flex: none;
  }
  h3,
  p {
    margin: 0.2rem 0;
    white-space: normal;
  }
  .btn {
    flex: none;
  }
</style>
