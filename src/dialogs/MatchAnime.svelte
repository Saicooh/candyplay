<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { Search, Check, RotateCw } from '@lucide/svelte'
  import { artwork } from '../state/artwork.svelte'
  import { trackers } from '../state/tracking.svelte'
  import { shortFacts, type Anime, type Selection } from '../lib/artwork'
  import { seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { notices } from '../state/notices.svelte'
  import Artwork from '../parts/Artwork.svelte'
  import LoadingRows from '../parts/LoadingRows.svelte'
  const m = dialogs.media!
  const turn = dialogs.turn
  let info = $derived(artwork.of(m))
  let query = $state(m.title)
  let results = $state.raw<Anime[]>([])
  let busy = $state(false)
  let searching = $state(false)
  let message = $state('')
  async function search(e: SubmitEvent) {
    e.preventDefault()
    if (!query.trim() || busy) return
    searching = busy = true
    message = t('dialogs.match.searching')
    results = []
    try {
      results = await invoke<Anime[]>('search_art', { query: query.trim() })
      message = t(results.length ? 'dialogs.match.choose' : 'dialogs.match.noResults')
    } catch (e) {
      message = String(e)
    } finally {
      searching = busy = false
    }
  }
  async function use(selection?: Selection) {
    if (busy) return
    busy = true
    message = t('dialogs.match.updating')
    try {
      const found = await artwork.resolve(m, selection)
      if (turn !== dialogs.turn) return
      if (!selection && !found) {
        message = t('dialogs.match.unclear')
        return
      }
      dialogs.close()
      notices.show(t(found ? 'dialogs.match.updated' : 'dialogs.match.local'))
    } catch (e) {
      message = String(e)
    } finally {
      busy = false
    }
  }
</script>

<div class="summary-art">
  <div class="poster"><Artwork item={m} /></div>
  <div>
    <p>{m.title} / {seasonName(m.season)}</p>
    {#if info}
      <h2>{info.title}</h2>
      <p class="metadata">
        {#each shortFacts(info) as fact}<span>{fact}</span>{/each}
        <span>
          {info.selection.source !== 'anilist'
            ? 'TMDB'
            : info.tmdb
              ? t('dialogs.match.bothSources')
              : 'AniList'}
          {#if trackers.anilist.user && info.selection.source === 'anilist'}#{info.selection.id}{/if}
        </span>
        {#if trackers.mal.user && info.malId}<span>MyAnimeList #{info.malId}</span>{/if}
      </p>
      <div class="synopsis">{info.synopsis}</div>
    {:else}<h3>{t('dialogs.match.noInfo')}</h3>
    {/if}
  </div>
</div>
<form onsubmit={search}>
  <input
    aria-label={t('dialogs.match.animeTitle')}
    bind:value={query}
    maxlength="180"
    placeholder={t('dialogs.match.animeTitle')}
  />
  <button class="btn primary" disabled={busy || !query.trim()}
    ><Search />{t('dialogs.match.search')}</button
  >
</form>
<p class="feedback" role="status">
  {message ||
    t('dialogs.match.sources', {
      sources: artwork.tmdb ? t('dialogs.match.bothSources') : 'AniList',
    })}
</p>
<div class="matches" aria-busy={busy}>
  {#if searching}<LoadingRows rows={6} />{/if}
  {#each results as a}
    <button class="reveal" disabled={busy} onclick={() => use(a.selection)}>
      <div>
        <h3>{a.title}</h3>
        <small class="metadata">
          {#if a.native && a.native !== a.title}<span>{a.native}</span>{/if}
          {#each shortFacts(a) as fact}<span>{fact}</span>{/each}
          {#if trackers.mal.user && a.malId}<span>MyAnimeList #{a.malId}</span>{/if}
        </small>
      </div>
      <span
        >{a.selection.source === 'anilist'
          ? 'AniList'
          : 'TMDB'}{#if trackers.anilist.user && a.selection.source === 'anilist'}
          #{a.selection.id}{/if}</span
      >
      {#if a.selection.id === info?.selection.id && a.selection.source === info.selection.source}<Check
        />{/if}
    </button>
  {/each}
</div>
<div class="actions end">
  <button class="btn plain first" disabled={busy} onclick={() => use({ source: 'local', id: 0 })}
    >{t('dialogs.match.onlyLocal')}</button
  >
  <button class="btn outline" disabled={busy} onclick={() => use()}
    ><RotateCw />{t('dialogs.match.auto')}</button
  >
</div>

<style>
  .summary-art {
    display: grid;
    grid-template-columns: 8.5rem minmax(0, 1fr);
    gap: 1.6rem;
    align-items: center;
    margin: 1.3rem 0 1.8rem;
  }
  .summary-art p {
    margin: 0.3rem 0 0.55rem;
    color: var(--muted);
  }
  h2,
  h3 {
    overflow-wrap: anywhere;
  }
  .synopsis {
    line-height: 1.5;
    font-size: 0.97rem;
    max-height: 8rem;
    overflow: auto;
    color: var(--secondary);
    user-select: text;
    padding-right: 0.6rem;
  }
  form {
    display: flex;
    gap: 1rem;
  }
  form input {
    flex: 1;
    cursor: text;
  }
  .feedback {
    font-size: 0.94rem;
    margin: 0.8rem 0;
  }
  .matches {
    max-height: 29vh;
    overflow: auto;
    margin-bottom: 1rem;
  }
  .matches button {
    display: flex;
    justify-content: start;
    text-align: left;
    width: 100%;
    border-bottom: 1px solid var(--line);
    padding: 0.7rem 1rem;
  }
  .matches button:hover {
    background: var(--control);
  }
  .matches button > span {
    margin-left: auto;
    color: var(--muted);
  }
  .actions {
    border-top: 1px solid var(--line);
    padding-top: 1rem;
  }
</style>
