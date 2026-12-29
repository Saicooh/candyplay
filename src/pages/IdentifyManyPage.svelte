<script lang="ts">
  import { onDestroy } from 'svelte'
  import { ArrowLeft, Info, Link, ListOrdered } from '@lucide/svelte'
  import { linkMany } from '../commands/episodes'
  import { basename } from '../lib/format'
  import { t } from '../lib/i18n'
  import { inOrder, place, repeated } from '../lib/placing'
  import { key } from '../lib/titles'
  import type { Media } from '../lib/types'
  import SeriesPicker from '../parts/SeriesPicker.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  let { many }: { many: Media[] } = $props()
  // A header search can unmount this form before the user finishes editing.
  // svelte-ignore state_referenced_locally
  const editing = router.identifying!
  // svelte-ignore state_referenced_locally
  let files = $state(editing.placing?.files ?? place(many))
  const names = $derived(new Map(many.map((m) => [m.id, basename(m.path)])))
  // svelte-ignore state_referenced_locally
  const mixed = new Set(files.map((f) => f.season)).size > 1
  let query = $state(editing.placing?.query ?? '')
  let title = $state(editing.placing?.title ?? '')
  /** Empty when the files come from several seasons and each one keeps its own. */
  let season = $state<number | null | undefined>(
    // svelte-ignore state_referenced_locally
    editing.placing ? editing.placing.season : mixed ? undefined : files[0].season,
  )
  onDestroy(() => {
    editing.placing = { files: $state.snapshot(files), query, title, season }
  })
  let placed = $derived(files.map((f) => ({ ...f, season: season ?? f.season })))
  let again = $derived(repeated(placed, library.titles.exact(key(title))))
  const cancel = () => (router.identifying = undefined)
</script>

<button class="back" onclick={cancel}><ArrowLeft />{t('places.folders')}</button>
<h1>{t('identify.many.title', { n: files.length })}</h1>
<form
  class="settings-layout identify"
  onsubmit={(e) => {
    e.preventDefault()
    if (title.trim()) linkMany(title.trim(), placed)
  }}
>
  <section>
    <div class="top">
      <h2>{t('identify.many.numbers')}</h2>
      {#if season != null}
        <button
          type="button"
          class="btn outline"
          onclick={() => (files = inOrder(files, files[0].episode ?? 1))}
          ><ListOrdered size={17} />{t('identify.many.order')}</button
        >
      {/if}
    </div>
    <ol>
      {#each files as f, i (f.id)}
        <li>
          <div>
            <span title={names.get(f.id)}>{names.get(f.id)}</span>
            {#if again.has(f.id)}<small>{t('identify.many.version')}</small>{/if}
          </div>
          {#if season == null}<small>{t('format.season', { n: f.season })}</small>{/if}
          <input
            required
            type="number"
            min="0"
            max="99999"
            aria-label={t('identify.many.episodeOf', { file: names.get(f.id) ?? '' })}
            bind:value={files[i].episode}
          />
        </li>
      {/each}
    </ol>
  </section>
  <div class="target">
    <h2>{t('identify.choose')}</h2>
    <SeriesPicker bind:query bind:title note={(s) => t('counts.episodes', { n: s.items.length })} />
    <label>
      {t('fields.season')}<input
        required={!mixed}
        type="number"
        min="0"
        max="999"
        placeholder={t('identify.many.ownSeason')}
        bind:value={season}
      />
    </label>
    <p class="keys-note"><Info size={17} />{t('identify.many.unchanged')}</p>
    <div class="actions">
      <button type="button" class="btn plain" onclick={cancel}>{t('common.cancel')}</button>
      <button class="btn primary" type="submit" disabled={!title.trim()}>
        <Link />{t('identify.many.link', { n: files.length })}
      </button>
    </div>
  </div>
</form>

<style>
  .target {
    min-width: 0;
    padding-left: clamp(2rem, 4vw, 4.5rem);
  }
  .target h2 {
    margin-bottom: 1.2rem;
  }
  .target label input {
    width: 47%;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 0.8rem;
    margin-bottom: 0.8rem;
  }
  .top h2 {
    margin: 0;
  }
  /* Keep both headings on the same line. */
  .top .btn {
    margin-block: -0.5rem;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0 0.7rem 0 0;
    max-height: max(18rem, 100dvh - 21rem);
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
  }
  li {
    display: flex;
    align-items: center;
    gap: 1rem;
    min-height: 3.6rem;
    border-top: 1px solid var(--line);
  }
  li:first-child {
    border: 0;
  }
  li div {
    flex: 1;
    min-width: 0;
  }
  li span {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  li input {
    width: 5.2rem;
    flex: none;
  }
  @media (max-width: 900px) {
    .target {
      padding: 0;
    }
    ol {
      max-height: 18rem;
    }
  }
</style>
