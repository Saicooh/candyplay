<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { Undo2 } from '@lucide/svelte'
  import { t, locale } from '../lib/i18n'
  import { seasonName } from '../lib/format'
  import type { Activity } from '../lib/activity'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { imports, lists, type ListSync } from '../state/tracking.svelte'

  const time = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit' })
  const describe = (a: Activity) =>
    a.status ? t(`dialogs.activity.states.${a.status}`) + ' · ' + a.progress : '—'
  let confirm = $state('')
  let error = $state('')
  let saving = $state(false)
  let done = $state(false)

  let rows = $derived(
    [
      ...lists.flatMap((list) =>
        list.recent.map((r, i, all) => ({
          ...r,
          list,
          id: list.provider + r.key,
          text: describe(r.before) + ' → ' + describe(r.after),
          restore: r.before.status ? t('tracking.undo') : t('tracking.remove'),
          reason:
            all.findIndex((entry) => entry.after.mediaId === r.after.mediaId) < i
              ? t('dialogs.syncHistory.newer')
              : !r.after.revision
                ? t('dialogs.syncHistory.unverified')
                : '',
        })),
      ),
      ...imports.map((r) => ({
        ...r,
        list: undefined,
        id: 'local' + r.key,
        text: t('dialogs.syncHistory.imported', { n: r.count }),
        restore: t('dialogs.syncHistory.restore', { n: r.count }),
        reason: '',
      })),
    ].sort((a, b) => b.at - a.at),
  )

  onMount(() => {
    void Promise.all(lists.map((list) => list.reloadHistory())).catch((e) => (error = String(e)))
  })
  async function undo(key: number, list?: ListSync) {
    if (saving) return
    saving = true
    error = ''
    done = false
    try {
      if (list) await list.undo(key)
      else {
        await invoke('undo_import', { key })
        const i = imports.findIndex((r) => r.key === key)
        if (i >= 0) imports.splice(i, 1)
        await library.reload()
      }
      done = true
    } catch (e) {
      error =
        !list && String(e) === t('native.tracking.changed') ? t('dialogs.syncHistory.stale') : String(e)
    } finally {
      confirm = ''
      saving = false
    }
  }
</script>

<p>{t('dialogs.syncHistory.note')}</p>
<div class="log">
  {#each rows as row (row.id)}
    <div class="entry">
      <img
        src={row.list
          ? row.list.provider === 'mal'
            ? '/myanimelist.svg'
            : '/anilist.png'
          : '/candy.svg'}
        alt=""
      />
      <div class="summary">
        <small>{row.list?.name ?? 'Candyplay'} · {time.format(row.at)}</small>
        <strong>{row.title}{row.season ? ' / ' + seasonName(row.season) : ''}</strong>
        <span>{row.text}</span>
        {#if row.reason}<small>{row.reason}</small>{/if}
      </div>
      {#if confirm === row.id && !row.reason}
        <div class="actions">
          <button class="btn plain" disabled={saving} onclick={() => (confirm = '')}
            >{t('common.cancel')}</button
          >
          <button
            class="btn primary"
            disabled={saving || !!row.list?.busy}
            onclick={() => undo(row.key, row.list)}
          >
            {saving ? t('settings.footer.saving') : row.restore}
          </button>
        </div>
      {:else if !row.reason}
        <button
          class="btn outline"
          disabled={saving || !!row.list?.busy}
          onclick={() => {
            confirm = row.id
            error = ''
            done = false
          }}
        >
          <Undo2 size={16} />{t('tracking.undo')}
        </button>
      {/if}
    </div>
  {:else}
    <p>{t('dialogs.syncHistory.empty')}</p>
  {/each}
</div>
{#if error}<span role="alert">{error}</span>{:else if done}<span role="status"
    >{t('dialogs.syncHistory.done')}</span
  >{/if}
<div class="actions end">
  <button class="btn primary" onclick={dialogs.close}>{t('common.close')}</button>
</div>

<style>
  .log {
    overflow-y: auto;
    scrollbar-width: thin;
    min-height: 3rem;
  }
  .entry {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.6rem 0.95rem;
    border-top: 1px solid var(--line);
    padding: 0.9rem 0.35rem;
  }
  .summary {
    display: grid;
    gap: 0.16rem;
    flex: 1 1 14rem;
    overflow-wrap: anywhere;
    min-width: 0;
  }
  .entry img {
    width: 2rem;
    border-radius: 0.4rem;
  }
  .entry .actions {
    margin: 0 0 0 auto;
    flex-wrap: wrap;
  }
  .entry button {
    font-size: 0.93rem;
    min-height: 2.4rem;
    padding-inline: 0.9rem;
  }
  small,
  .summary span {
    color: var(--secondary);
  }
  [role='alert'] {
    color: var(--alert);
  }
  [role='status'] {
    color: var(--accent);
  }
  .actions.end {
    margin-top: 0.85rem;
  }
</style>
