<script lang="ts">
  import { ListPlus, Trash2, Pencil, ListVideo, Check } from '@lucide/svelte'
  import { queue } from '../state/queue.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { t } from '../lib/i18n'
  import { readPlaylists, rememberQueue, recoverQueue, type Playlist } from '../lib/collection'
  const key = library.sample ? 'demoPlaylists' : 'playlists'
  let lists = $state.raw(readPlaylists(localStorage.getItem(key)))
  let name = $state('')
  let edit = $state.raw<Playlist>()
  let confirm = $state.raw<Playlist>()
  let selected = $state.raw<Playlist>()
  let existing = $derived(lists.find((l) => l.name.toLowerCase() === name.trim().toLowerCase()))
  let recovered = $derived(selected && recoverQueue(selected, library.db.items, library.unavailable))
  function store(next: Playlist[]) {
    try {
      localStorage.setItem(key, JSON.stringify(next))
      lists = next
      edit = confirm = selected = undefined
      name = ''
    } catch (e) {
      notices.fail(e)
    }
  }
  function save(ev: SubmitEvent) {
    ev.preventDefault()
    if (!name.trim() || (edit && existing && existing !== edit)) return
    if (edit) store(lists.map((l) => (l === edit ? { ...l, name: name.trim() } : l)))
    else if (queue.items.length)
      store([rememberQueue(name, queue.items), ...lists.filter((l) => l !== existing)])
  }
  function load(append: boolean) {
    if (!recovered?.ids.length) return
    queue.ids = append ? [...new Set([...queue.ids, ...recovered.ids])] : recovered.ids
    selected = undefined
  }
</script>

{#if queue.items.length || edit}
  <form onsubmit={save}>
    <input aria-label={t('one.name')} placeholder={t('one.name')} maxlength="70" bind:value={name} />
    <button class="btn plain" disabled={!name.trim() || !!(edit && existing && existing !== edit)}>
      <Check size={16} />{edit ? t('one.rename') : existing ? t('one.replace') : t('one.save')}
    </button>
    {#if edit}<button
        class="btn plain"
        type="button"
        onclick={() => {
          edit = undefined
          name = ''
        }}>{t('common.cancel')}</button
      >{/if}
  </form>
{/if}
{#if lists.length}
  <h3>{t('one.saved')}</h3>
  {#each lists as l (l.name)}
    <div class="saved">
      <button
        class="grow"
        onclick={() => {
          selected = selected === l ? undefined : l
          confirm = undefined
        }}><ListVideo size={18} /><span>{l.name}</span> · {l.files.length}</button
      >
      <button
        class="icon"
        aria-label={t('one.rename')}
        onclick={() => {
          edit = l
          name = l.name
          selected = confirm = undefined
        }}><Pencil /></button
      >
      <button
        class="icon"
        aria-label={t('one.delete')}
        onclick={() => {
          confirm = l
          selected = undefined
        }}><Trash2 /></button
      >
    </div>
    {#if confirm === l}
      <div class="saved">
        <button class="btn plain" onclick={() => (confirm = undefined)}>{t('common.cancel')}</button>
        <button class="btn plain" onclick={() => store(lists.filter((item) => item !== l))}
          >{t('one.confirmDelete')}</button
        >
      </div>
    {:else if selected === l && recovered}
      {#if recovered.missing}<p>{t('one.unlinked', { n: recovered.missing })}</p>{/if}
      <div class="saved">
        <button class="btn plain" disabled={!recovered.ids.length} onclick={() => load(false)}
          >{t('one.load')}</button
        >
        {#if queue.items.length}<button
            class="btn plain"
            disabled={!recovered.ids.length}
            onclick={() => load(true)}><ListPlus />{t('one.append')}</button
          >{/if}
      </div>
    {/if}
  {/each}
{/if}

<style>
  .saved,
  form,
  .grow {
    display: flex;
    align-items: center;
    gap: 0.55rem;
  }
  form {
    margin: 1rem 0;
    flex-wrap: wrap;
  }
  input {
    min-width: 0;
    flex: 1;
  }
  .saved {
    padding: 0.28rem 0;
    flex-wrap: wrap;
  }
  .grow {
    min-width: 0;
    flex: 1;
    text-align: left;
    padding: 0.5rem 0;
  }
  .grow span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .grow:hover {
    color: var(--accent);
  }
  h3 {
    margin: 1rem 0 0.4rem;
  }
</style>
