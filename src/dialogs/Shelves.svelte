<script lang="ts">
  import {
    Plus,
    Pencil,
    Trash2,
    FolderHeart,
    Sparkles,
    ArrowLeft,
    Check,
    Bookmark,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { readCollections, saveCollections } from '../commands/shelves'
  import { t } from '../lib/i18n'
  import { genre } from '../lib/artwork'
  import { members, seriesKey, type Collection } from '../lib/shelves'
  import { artwork } from '../state/artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import { notices } from '../state/notices.svelte'
  import Artwork from '../parts/Artwork.svelte'
  import Scenes from './Scenes.svelte'

  let lists = $state<Collection[]>([])
  // Until the collections arrive, a save would replace them.
  let ready = $state(false)
  onMount(async () => {
    try {
      lists = await readCollections()
      ready = true
    } catch (e) {
      notices.fail(e)
    }
  })
  let current = $state('')
  let selected = $derived(lists.find((x) => x.id === current))
  let draft = $state<Collection>()
  let query = $state('')
  let scenes = $state(false)
  let confirm = $state(false)
  let results = $derived.by(() => {
    const list = draft ?? selected
    return list ? members(list, library.visible, artwork.of) : []
  })
  let genres = $derived(
    [
      ...new Set(library.visible.flatMap((s) => s.items.flatMap((m) => artwork.of(m)?.genres ?? []))),
    ].sort(),
  )
  function edit(x?: Collection) {
    query = ''
    confirm = false
    draft = x
      ? $state.snapshot(x)
      : {
          id: crypto.randomUUID(),
          name: '',
          smart: false,
          status: '',
          limit: null,
          genre: '',
          selected: [],
        }
  }
  function toggle(key: string) {
    if (!draft) return
    draft.selected = draft.selected.includes(key)
      ? draft.selected.filter((x) => x !== key)
      : [...draft.selected, key]
  }
  async function save(remove = false) {
    const value = draft
    if (!value || (!remove && !value.name.trim())) return
    const rest = lists.filter((x) => x.id !== value.id)
    const next = remove ? rest : [{ ...value, name: value.name.trim() }, ...rest]
    try {
      await saveCollections($state.snapshot(next))
      lists = next
      current = remove ? '' : value.id
      draft = undefined
      confirm = false
      dialogs.element.scrollTop = 0
    } catch (e) {
      notices.fail(e)
    }
  }
</script>

{#if draft}
  <form
    onsubmit={(e) => {
      e.preventDefault()
      save()
    }}
  >
    <div class="shelf-bar">
      <input
        required
        maxlength="80"
        placeholder={t('shelf.name')}
        aria-label={t('shelf.name')}
        bind:value={draft.name}
      />
      <select bind:value={draft.smart} aria-label={t('shelf.kind')}>
        <option value={false}>{t('shelf.manual')}</option>
        <option value={true}>{t('shelf.smart')}</option>
      </select>
    </div>
    {#if draft.smart}
      <p>{t('shelf.auto')}</p>
      <div class="rules">
        <select aria-label={t('shelf.state')} bind:value={draft.status}>
          <option value="">{t('shelf.state')}</option>
          {#each ['watching', 'pending', 'paused', 'finished'] as const as state}<option value={state}
              >{t(`filters.${state}`)}</option
            >{/each}
        </select>
        {#if genres.length}<select aria-label={t('shelf.genre')} bind:value={draft.genre}>
            <option value="">{t('shelf.genre')}</option>
            {#each genres as g}<option value={g}>{genre(g)}</option>{/each}
          </select>{/if}
        <label
          >{t('shelf.max')}
          <input type="number" min="1" max="9999" placeholder="∞" bind:value={draft.limit} /></label
        >
      </div>
    {:else}
      <input
        type="search"
        placeholder={t('shelf.search')}
        aria-label={t('shelf.search')}
        bind:value={query}
      />
    {/if}
    <div class="pick">
      {#each draft.smart ? results : library.visible.filter((s) => s.title
              .toLowerCase()
              .includes(query.trim().toLowerCase())) as s (s.title)}
        <label>
          {#if !draft.smart}<input
              class="tick"
              type="checkbox"
              checked={draft.selected.includes(seriesKey(s.current))}
              onchange={() => toggle(seriesKey(s.current))}
            />{/if}
          <span class="poster"><Artwork item={s.current} /></span>
          <span>{s.title}</span>
        </label>
      {:else}<small>{t('shelf.none')}</small>{/each}
    </div>
    <div class="shelf-bar foot">
      {#if confirm}
        <strong>{t('shelf.deleteAsk')}</strong>
        <button type="button" class="btn" onclick={() => (confirm = false)}>{t('shelf.cancel')}</button>
        <button type="button" class="btn primary" onclick={() => save(true)}>{t('shelf.remove')}</button>
      {:else}
        {#if selected}<button
            type="button"
            class="icon"
            aria-label={t('shelf.remove')}
            title={t('shelf.remove')}
            onclick={() => (confirm = true)}><Trash2 /></button
          >{/if}
        <small>{t('shelf.count', { n: results.length })}</small>
        <button type="button" class="btn plain" onclick={() => (draft = undefined)}
          >{t('shelf.cancel')}</button
        >
        <button class="btn primary" disabled={!draft.name.trim()}><Check />{t('shelf.save')}</button>
      {/if}
    </div>
  </form>
{:else if selected}
  <div class="shelf-bar">
    <button class="icon" aria-label={t('shelf.back')} onclick={() => (current = '')}
      ><ArrowLeft /></button
    >
    <h3>{selected.name}</h3>
    <button class="btn plain" onclick={() => edit(selected)}><Pencil />{t('shelf.edit')}</button>
  </div>
  <div class="grid">
    {#each results as s (s.title)}
      <button
        onclick={() => {
          dialogs.close()
          router.open(s)
        }}
      >
        <span class="poster"><Artwork item={s.current} /></span>
        <b>{s.title}</b>
      </button>
    {:else}<p>{t('shelf.none')}</p>{/each}
  </div>
{:else}
  <div class="shelf-bar top">
    <div class="tabs">
      <button class={{ active: !scenes }} aria-pressed={!scenes} onclick={() => (scenes = false)}
        ><FolderHeart />{t('shelf.collections')}</button
      >
      <button class={{ active: scenes }} aria-pressed={scenes} onclick={() => (scenes = true)}
        ><Bookmark />{t('shelf.scenes')}</button
      >
    </div>
    {#if !scenes && lists.length}<button class="btn" onclick={() => edit()}
        ><Plus />{t('shelf.new')}</button
      >{/if}
  </div>
  {#if scenes}<Scenes />
  {:else if ready}
    <div class="cards">
      {#each lists.map( (x) => ({ x, items: members(x, library.visible, artwork.of) }) ) as { x, items } (x.id)}
        <button class="collection" onclick={() => (current = x.id)}>
          <span class="stack">
            {#each items.slice(0, 3) as s}<span class="poster"><Artwork item={s.current} /></span>
            {:else}<FolderHeart />{/each}
          </span>
          <span>
            <b>{x.name}</b>
            <small
              >{#if x.smart}<Sparkles size={15} />{/if}
              {x.smart ? t('shelf.smart') + ' · ' : ''}{t('shelf.count', { n: items.length })}</small
            >
          </span>
        </button>
      {:else}
        <div class="intro">
          <FolderHeart size={36} />
          <h3>{t('shelf.begin')}</h3>
          <p>{t('shelf.hint')}</p>
          <button class="btn primary" onclick={() => edit()}><Plus />{t('shelf.new')}</button>
        </div>
      {/each}
    </div>
  {/if}
{/if}

<style>
  .shelf-bar,
  .rules,
  .pick label,
  .rules label,
  .collection,
  small {
    display: flex;
    align-items: center;
    gap: 0.8rem;
  }
  .shelf-bar,
  .rules {
    flex-wrap: wrap;
    margin-bottom: 1rem;
  }
  .top {
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
    padding-bottom: 0.25rem;
  }
  .shelf-bar h3,
  .foot strong,
  .foot small {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .shelf-bar > input {
    flex: 1;
    min-width: 10rem;
  }
  .tabs button {
    gap: 0.5rem;
  }
  .tabs :global(svg) {
    width: 1.18rem;
  }
  .pick {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 19rem), 1fr));
    max-height: min(38vh, 24rem);
    min-height: 5.2rem;
    overflow: auto;
    gap: 0.35rem;
    margin: 0.7rem 0;
  }
  .pick label {
    cursor: pointer;
    padding: 0.45rem 0.65rem;
    border-radius: 0.65rem;
    overflow-wrap: anywhere;
    justify-content: start;
  }
  .pick label:has(:checked) {
    background: var(--active);
    color: var(--accent);
  }

  .pick label:hover,
  .collection:hover {
    background: var(--hover);
  }
  .pick .poster {
    flex: none;
    width: 2.2rem;
    border-radius: 0.3rem;
  }
  input[type='search'] {
    width: 100%;
    flex: none;
  }
  .pick input.tick:not(:checked):before {
    visibility: hidden;
  }
  input[type='number'] {
    width: 6rem;
  }
  .foot {
    position: sticky;
    bottom: 0;
    background: var(--panel);
    margin: 1rem 0 0;
    border-top: 1px solid var(--line);
    padding-top: 1rem;
  }
  .intro {
    grid-column: 1/-1;
    text-align: center;
    padding: 2rem 0;
    color: var(--accent);
  }
  .intro h3 {
    color: var(--fg);
    margin: 0.75rem 0 0.4rem;
  }
  .intro p {
    max-width: 29rem;
    margin: 0 auto 1.45rem;
  }
  .cards,
  .grid {
    display: grid;
    gap: 1rem;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 21rem), 1fr));
  }
  .grid {
    grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
  }
  .grid button {
    display: block;
    text-align: left;
    align-self: start;
  }
  .grid button:hover {
    color: var(--accent);
  }
  .grid .poster {
    display: block;
    margin-bottom: 0.5rem;
  }
  b {
    overflow-wrap: anywhere;
  }
  .collection {
    padding: 1rem;
    text-align: left;
    background: var(--control);
    border-radius: 0.9rem;
    justify-content: start;
  }
  .stack {
    width: 5.8rem;
    position: relative;
    flex: none;
    height: 5.4rem;
    display: grid;
    place-items: center;
    color: var(--accent);
  }
  .stack .poster {
    width: 3.8rem;
    position: absolute;
    left: 0;
    z-index: 3;
    border: 1px solid var(--line);
  }
  .stack .poster:nth-child(2) {
    left: 1rem;
    transform: rotate(6deg);
    z-index: 2;
  }
  .stack .poster:nth-child(3) {
    left: 2rem;
    transform: rotate(12deg);
    z-index: 1;
  }
  small {
    font-size: 0.95rem;
    color: var(--muted);
    gap: 0.25rem;
    margin-top: 0.25rem;
  }
  @media (max-height: 590px) {
    form {
      display: flex;
      flex-direction: column;
      max-height: calc(100dvh - 11rem);
    }
    .pick {
      min-height: 4.3rem;
    }
    form p {
      margin-bottom: 0.65rem;
    }
    .foot {
      margin-top: 0;
      padding-top: 0.65rem;
    }
    .rules,
    .shelf-bar:not(.foot) {
      margin-bottom: 0.6rem;
    }
  }
</style>
