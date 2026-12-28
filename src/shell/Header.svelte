<script lang="ts">
  import { FolderOpen, ListVideo, Menu, Minus, Search, Square, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { t } from '../lib/i18n'
  import { keyCaps } from '../lib/shortcuts'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { win } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { queue } from '../state/queue.svelte'
  import { router } from '../state/router.svelte'
  let welcome = $derived(router.page === 'home' && !library.db.items.length)
  async function toggleDrawer() {
    router.drawer = !router.drawer
    await tick()
    if (router.drawer) document.querySelector<HTMLElement>('nav .active')?.focus()
  }
  function searchKeys(e: KeyboardEvent) {
    if (e.isComposing) return
    const first = (selector: string) => router.body.querySelector<HTMLElement>(selector)
    if (e.key === 'Enter' && router.page === 'results') {
      // Opening a series moves focus to Back, which the same Enter key could activate.
      e.preventDefault()
      first('.results button')?.click()
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      first('.results button, [data-series]')?.focus()
    }
  }
</script>

<header data-tauri-drag-region>
  {#if router.compact}<button
      class="icon burger"
      aria-label={t('header.menu')}
      aria-expanded={router.drawer}
      onclick={toggleDrawer}
    >
      <Menu />
    </button>{/if}
  <button class="brand" aria-label={'Candyplay · ' + t('places.home')} onclick={() => router.go('home')}>
    <img src="/candy.svg" alt="" /><span>candyplay</span>
  </button>
  {#if library.sample}<button class="demo" onclick={toggleExample} title={t('header.leaveExample')}>
      {t('header.example')}
      <X size={15} />
    </button>{/if}
  <div class="search" hidden={welcome}>
    <Search size={19} /><input
      aria-label={t('header.search')}
      placeholder={t('header.search')}
      bind:this={router.searchbox}
      value={router.query}
      onfocus={() => (router.drawer = false)}
      oninput={(event) => router.search(event.currentTarget.value)}
      onkeydown={searchKeys}
    />
    {#if router.query}<button
        aria-label={t('header.clearSearch')}
        onclick={() => {
          router.clearSearch()
          router.searchbox.focus()
        }}
      >
        <X />
      </button>{:else if preferences.saved.keys.search}<kbd
        >{keyCaps(preferences.saved.keys.search).join(' + ')}</kbd
      >{/if}
  </div>
  {#if queue.items.length}<button
      class="queue"
      title={t('dialogs.queue.title')}
      aria-label={t('header.queued', { n: queue.items.length })}
      onclick={() => dialogs.show('queue')}
    >
      <ListVideo /><span>{t('header.queue')}</span><b>{queue.items.length}</b>
    </button>{/if}
  {#if !welcome}<button
      class="open"
      onclick={chooseFile}
      title={t('actions.openFile')}
      aria-label={t('actions.openFile')}
    >
      <FolderOpen /><span>{t('actions.openFile')}</span>
    </button>{/if}
  {#if win}<div class="window">
      <button aria-label={t('header.minimize')} onclick={() => win?.minimize()}><Minus /></button><button
        aria-label={t('header.maximize')}
        onclick={() => win?.toggleMaximize()}
      >
        <Square size={14} />
      </button><button
        aria-label={t('common.close')}
        onclick={() =>
          preferences.dirty ? router.ask(() => win?.close(), { close: true }) : win?.close()}
      >
        <X />
      </button>
    </div>{/if}
</header>
