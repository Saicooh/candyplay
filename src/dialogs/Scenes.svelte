<script module lang="ts">
  // Keep edits as the user moves between tabs in the example library.
  const sampleNotes = new Map<number, string | null>()
</script>

<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { Play, Pencil, Trash2, Bookmark } from '@lucide/svelte'
  import { clock, place } from '../lib/format'
  import { t } from '../lib/i18n'
  import { play } from '../commands/playback.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { native } from '../state/native'
  type Scene = { id: number; media: number; image: string; note: string; at: number }
  let rows = $state<Scene[]>([])
  let busy = $state(false)
  let more = $state(false)
  let editing = $state(0)
  let removing = $state(0)
  let text = $state('')
  const sample = library.sample || !native
  async function load() {
    busy = true
    try {
      const found = sample
        ? library.db.items
            .filter((m) => m.sample?.frame && m.played && sampleNotes.get(m.id) !== null)
            .map((m) => ({
              id: m.id,
              media: m.id,
              at: m.position || 60,
              image: m.sample!.frame!,
              note: sampleNotes.get(m.id) ?? '',
            }))
        : await invoke<Scene[]>('scenes', { before: rows.at(-1)?.id ?? null })
      rows.push(...found)
      more = !sample && found.length === 40
    } catch (e) {
      notices.fail(e)
    } finally {
      busy = false
    }
  }
  onMount(() => {
    void load()
  })
  async function update(x: Scene, note: string | null) {
    busy = true
    try {
      if (sample) sampleNotes.set(x.id, note)
      else await invoke('edit_scene', { id: x.id, note })
      if (note === null) rows = rows.filter((r) => r !== x)
      else x.note = note
      editing = removing = 0
    } catch (e) {
      notices.fail(e)
    } finally {
      busy = false
    }
  }
</script>

{#each rows.flatMap((x) => {
  const m = library.find(x.media)
  return m && !library.isHidden(m.title) ? [{ x, m }] : []
}) as { x, m } (x.id)}
  <article>
    <button class="scene-link" onclick={() => play(m, { at: x.at, alone: true })}>
      <span><img alt="" src={x.image} /><small><Play size={13} />{clock(x.at)}</small></span>
      <span><b>{m.title}</b><small>{place(m)}</small>{x.note}</span>
    </button>
    {#if removing === x.id}
      <button disabled={busy} class="btn" onclick={() => (removing = 0)}>{t('shelf.cancel')}</button>
      <button disabled={busy} class="btn primary" onclick={() => update(x, null)}
        >{t('shelf.deleteScene')}</button
      >
    {:else}
      <button
        class="icon"
        aria-label={t('shelf.note')}
        title={t('shelf.note')}
        onclick={() => {
          editing = x.id
          removing = 0
          text = x.note
        }}><Pencil /></button
      >
      <button
        class="icon"
        aria-label={t('shelf.deleteScene')}
        title={t('shelf.deleteScene')}
        onclick={() => {
          removing = x.id
          editing = 0
        }}><Trash2 /></button
      >
    {/if}
    {#if editing === x.id}
      <form
        onsubmit={(e) => {
          e.preventDefault()
          update(x, text.trim())
        }}
      >
        <input
          maxlength="500"
          bind:value={text}
          aria-label={t('shelf.note')}
          placeholder={t('shelf.note')}
        />
        <button type="button" class="btn plain" onclick={() => (editing = 0)}>{t('shelf.cancel')}</button
        >
        <button disabled={busy} class="btn primary">{t('shelf.save')}</button>
      </form>
    {/if}
  </article>
{:else}
  {#if !busy}<div class="intro">
      <Bookmark size={34} />
      <p>{t('shelf.sceneHint')}</p>
    </div>{/if}
{/each}
{#if more}<button class="btn" disabled={busy} onclick={load}>{t('shelf.more')}</button>{/if}

<style>
  article,
  form,
  .scene-link,
  small {
    display: flex;
    align-items: center;
    gap: 0.6rem;
  }
  article {
    padding: 0.8rem 0;
    border-bottom: 1px solid var(--line);
    flex-wrap: wrap;
  }
  .scene-link {
    flex: 1;
    min-width: 15rem;
    text-align: left;
    justify-content: start;
    gap: 1.2rem;
    overflow-wrap: anywhere;
  }
  .scene-link:hover b,
  .intro {
    color: var(--accent);
  }
  .scene-link span:first-child {
    position: relative;
    flex: none;
    width: clamp(8rem, 16vw, 12rem);
  }
  img {
    width: 100%;
    aspect-ratio: 16/9;
    object-fit: contain;
    display: block;
    background: #101014;
    border-radius: 0.6rem;
  }
  small {
    color: var(--muted);
    margin: 0.28rem 0;
  }
  img + small {
    position: absolute;
    bottom: 0.15rem;
    right: 0.5rem;
    color: white;
    background: #111c;
    border-radius: 0.3rem;
    padding: 0.18rem 0.44rem;
    gap: 0.25rem;
  }
  form {
    flex-basis: 100%;
  }
  input {
    min-width: 0;
    flex: 1;
  }
  .intro {
    padding: 2rem;
    text-align: center;
  }
  .intro p {
    max-width: 26rem;
    margin: 1rem auto;
  }
</style>
