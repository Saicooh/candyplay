<script lang="ts">
  import { DatabaseBackup, Download, FileText, RotateCw } from '@lucide/svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { version } from '../package.json'
  import { readReport, saveReport } from './commands/report'
  import { t } from './lib/i18n'
  import type { AutoCopy, Trouble } from './lib/types'
  import CopyList from './parts/CopyList.svelte'
  import Toast from './shell/Toast.svelte'
  import WindowButtons from './shell/WindowButtons.svelte'
  import { shareTexts } from './state/native'
  import { notices } from './state/notices.svelte'
  import { preferences } from './state/preferences.svelte'
  let { trouble }: { trouble: Trouble } = $props()
  let copies = $state.raw<AutoCopy[]>()
  let busy = $state(false)
  // A locked or newer library may be fine, so only offer to replace one that is lost.
  let lost = $derived(trouble.kind === 'damaged' || trouble.kind === 'missing')
  shareTexts()
    .then(() => invoke<AutoCopy[]>('copies'))
    .then((found) => (copies = found))
    .catch(notices.fail)

  async function recover(name: string | null) {
    busy = true
    try {
      await invoke('recover', { name })
      location.reload()
    } catch (e) {
      notices.fail(e)
      busy = false
    }
  }
</script>

<div class={['shell', { light: preferences.light }]} style:--pink={preferences.look.accent}>
  <header data-tauri-drag-region>
    <span class="brand"><img src="/candy.svg" alt="" />candyplay</span>
    <WindowButtons />
  </header>
  <main>
    <section>
      <DatabaseBackup />
      <h1>{t(`recovery.${trouble.kind}.title`)}</h1>
      <p>{t(`recovery.${trouble.kind}.text`, { version })}</p>
      {#if trouble.error}<p class="detail">{trouble.error}</p>{/if}
      {#if lost && copies}
        {#if copies.length}
          <h2>{t('recovery.copies')}</h2>
          <CopyList {copies} disabled={busy} onpick={(copy) => recover(copy.name)} />
        {:else}
          <p>{t('recovery.noCopies')}</p>
        {/if}
      {/if}
      <div class="actions">
        {#if trouble.kind === 'newer'}
          <button
            class="btn primary"
            onclick={() => invoke('open_resource', { target: 'latest' }).catch(notices.fail)}
          >
            <Download />{t('recovery.update')}
          </button>
        {/if}
        {#if lost}
          <button class="btn" disabled={busy || !copies} onclick={() => recover(null)}>
            {t('recovery.empty')}
          </button>
        {:else}
          <button class="btn" onclick={() => location.reload()}>
            <RotateCw />{t('recovery.retry')}
          </button>
        {/if}
        {#if trouble.kind !== 'newer'}
          <button class="btn plain" onclick={() => readReport().then(saveReport).catch(notices.fail)}>
            <FileText />{t('recovery.report')}
          </button>
        {/if}
      </div>
    </section>
  </main>
  <Toast />
</div>

<style>
  .shell {
    --top: 4.38rem;
    grid-template-columns: minmax(0, 1fr);
  }
  header {
    flex-wrap: nowrap;
    padding: 0 0 0 1.55rem;
  }
  .brand {
    display: flex;
    align-items: center;
  }
  main {
    display: grid;
    padding: 1rem var(--pad) var(--pad);
  }
  section {
    width: min(42rem, 100%);
    margin: auto;
  }
  section > :global(svg) {
    width: 2.6rem;
    height: 2.6rem;
    color: var(--accent);
  }
  h1 {
    margin: 0.9rem 0 0.8rem;
  }
  h2 {
    margin: 1.8rem 0 0.4rem;
    font-size: 1.15rem;
  }
  p {
    margin-bottom: 0.8rem;
    line-height: 1.6;
    color: var(--secondary);
    user-select: text;
  }
  .detail {
    font-size: 0.9rem;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .actions {
    flex-wrap: wrap;
    margin-top: 1.6rem;
  }
</style>
