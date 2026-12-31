<script lang="ts">
  import {
    Files,
    FolderSearch,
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
  import { groupMissing, missingEpisodes } from '../lib/collection'
  import { episodeTitle, episodeName, seasonName, basename } from '../lib/format'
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
  let includeEarlier = $state(false)
  let gaps = $derived(
    groupMissing(
      missingEpisodes(
        library.visible.filter((s) => match(s.current)),
        library.offline,
        knownEnd,
        includeEarlier,
      ),
    ),
  )
  const folderPath = (m: Media) => library.db.folders.find((f) => f.id === m.folder)?.path
  function update(m: Media) {
    if (m.folder !== null) {
      void refresh(m.folder)
    } else {
      dialogs.close()
      router.go('folders')
    }
  }
</script>

<div class="toolbar">
  <div class="tabs">
    {#each tabs as id}<button
        class={{ active: tab === id }}
        aria-pressed={tab === id}
        onclick={() => (tab = id)}>{t(`one.${id}`)}</button
      >{/each}
  </div>
  <div class="finder">
    <Search size={17} /><input
      type="search"
      aria-label={t('one.search')}
      placeholder={t('one.search')}
      bind:value={search}
    />
  </div>
</div>
{#if tab === 'gaps'}
  <label class="earlier">
    <input type="checkbox" bind:checked={includeEarlier} />
    {t('one.includeEarlier')}
  </label>
  {#if linked.error}<p>
      {t('one.partial')} <button class="btn plain" onclick={linked.retry}>{t('one.retry')}</button>
    </p>{/if}
  {#if linked.busy}<p role="status">{t('one.checking')}</p>{/if}

  {#each gaps as group}
    <section>
      <h3>{group.title}<span>{seasonName(group.season)}</span></h3>
      {#each group.blocks as { item: m, reason, count, ranges }}
        <article>
          {#if reason === 'lost'}
            <FileQuestion />
            <div class="grow">
              <strong>{episodeName(m)}</strong>
              <p>{t('one.lost')}</p>
              <p class="path" title={m.path}>{basename(m.path)}</p>
            </div>
            <button class="btn outline" onclick={() => locate(m)}
              ><Search size={16} />{t('one.locate')}</button
            >
          {:else}
            {#if reason === 'offline'}<FolderX />{:else}<FolderSearch />{/if}
            <div class="grow">
              <strong>{t(reason === 'offline' ? 'one.offline' : 'one.gap', { n: count })}</strong>
              <p class="ranges">
                {ranges.map((r) => (r.from === r.to ? String(r.from) : r.from + '–' + r.to)).join(', ')}
              </p>
              {#if folderPath(m)}<p class="path" title={folderPath(m)}>{folderPath(m)}</p>{/if}
            </div>
            <button class="btn outline" disabled={!!notices.busy} onclick={() => update(m)}>
              <RefreshCw size={16} />{m.folder === null
                ? t('places.folders')
                : reason === 'offline'
                  ? t('one.retry')
                  : t('one.refresh')}
            </button>
          {/if}
        </article>
      {/each}
    </section>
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
  .toolbar,
  .finder,
  section h3 {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
  .toolbar {
    flex-wrap: wrap;
    justify-content: space-between;
    padding-bottom: 0.85rem;
    border-bottom: 1px solid var(--line);
    margin-bottom: 1rem;
  }
  label.earlier {
    width: fit-content;
    color: var(--secondary);
    font-size: 0.92rem;
    cursor: pointer;
    margin: 0 0 1rem;
  }
  .tabs {
    flex-wrap: wrap;
    gap: 0.2rem 1rem;
  }
  .finder {
    background: var(--control);
    color: var(--muted);
    padding-inline: 0.8rem;
    border-radius: 0.6rem;
    gap: 0.5rem;
    flex: 1 1 13rem;
    max-width: 19rem;
  }
  .finder:focus-within {
    outline: 2px solid var(--accent);
  }
  .finder input {
    background: transparent;
    color: var(--fg);
    border: 0;
    padding: 0;
    height: 2.45rem;
    width: 100%;
    min-width: 0;
    outline: none;
  }
  section + section {
    margin-top: 1.5rem;
  }
  section h3 {
    flex-wrap: wrap;
    overflow-wrap: anywhere;
    font-size: 1.14rem;
    margin-bottom: 0.6rem;
  }
  section h3 span,
  .path {
    color: var(--muted);
    font-size: 0.88rem;
    font-weight: 400;
  }
  section article {
    border: 0;
    background: var(--control);
    border-radius: 0.75rem;
    padding: 1rem;
    margin-top: 0.5rem;
  }
  section article > :global(svg) {
    align-self: flex-start;
    margin-top: 0.12rem;
  }
  .ranges {
    font-variant-numeric: tabular-nums;
    line-height: 1.6;
  }
  section .path {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  section .btn {
    font-size: 0.92rem;
    gap: 0.45rem;
    padding-inline: 0.85rem;
    background: var(--bg);
  }
  @media (max-width: 840px) {
    .finder {
      max-width: none;
      flex-basis: 100%;
    }
  }
  @media (max-height: 550px) {
    .toolbar {
      gap: 0.35rem;
      padding-bottom: 0.5rem;
      margin-bottom: 0.55rem;
    }
    section article {
      padding: 0.65rem 0.85rem;
    }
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
