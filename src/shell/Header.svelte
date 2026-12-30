<script lang="ts">
  import { FolderOpen, ListVideo, Menu, Search, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { t } from '../lib/i18n'
  import { discovery } from '../discovery/state.svelte'
  import { keyCaps } from '../lib/shortcuts'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { win } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import { queue } from '../state/queue.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import Face from '../together/Face.svelte'
  import WindowButtons from './WindowButtons.svelte'
  let people = $derived(room.on ? room.view!.people : [room.card])
  let welcome = $derived(router.page === 'home' && !library.db.items.length)
  let exploring = $derived(router.page === 'explore')
  let personal = $derived(router.page === 'lists' && !router.stats)
  let placeholder = $derived(
    t(personal ? 'lists.search' : exploring ? 'discovery.search' : 'header.search'),
  )
  function submit() {
    const q = discovery.input.trim()
    discovery.choose(q ? 'search' : 'trending', q)
    router.body.scrollTop = 0
  }
  function clear() {
    if (personal) router.listQuery = ''
    else if (exploring) discovery.choose('trending')
    else router.clearSearch()
    router.searchbox.focus()
  }
  async function toggleDrawer() {
    router.drawer = !router.drawer
    await tick()
    if (router.drawer) document.querySelector<HTMLElement>('nav .active')?.focus()
  }
  function searchKeys(e: KeyboardEvent) {
    if (e.isComposing) return
    if (personal && e.key === 'Escape' && router.listQuery) {
      e.preventDefault()
      clear()
      return
    }
    if (exploring && e.key === 'Enter') {
      e.preventDefault()
      submit()
      return
    }
    if (exploring && e.key === 'Escape' && discovery.input) {
      e.preventDefault()
      clear()
      return
    }
    const first = (selector: string) => router.body.querySelector<HTMLElement>(selector)
    if (e.key === 'Enter' && router.page === 'results') {
      // Opening a series moves focus to Back, which the same Enter key could activate.
      e.preventDefault()
      first('.results button')?.click()
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      first('.results button, [data-series], .card')?.focus()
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
  <button class="brand" aria-label={'Candyplay, ' + t('places.home')} onclick={() => router.go('home')}>
    <img src="/candy.svg" alt="" /><span>candyplay</span>
  </button>
  {#if library.sample}<button class="demo" onclick={toggleExample} title={t('header.leaveExample')}>
      {t('header.example')}
      <X size={15} />
    </button>{/if}
  <div class="search" hidden={welcome}>
    {#if exploring}<button onclick={submit} aria-label={placeholder}><Search size={19} /></button
      >{:else}<Search size={19} />{/if}<input
      aria-label={placeholder}
      {placeholder}
      maxlength={exploring ? 180 : undefined}
      bind:this={router.searchbox}
      value={personal ? router.listQuery : exploring ? discovery.input : router.query}
      onfocus={() => (router.drawer = false)}
      oninput={(event) => {
        const value = event.currentTarget.value
        if (personal) router.listQuery = value
        else if (!exploring) router.search(value)
        else {
          discovery.input = value
          if (!value && discovery.mode === 'search') discovery.choose('trending')
        }
      }}
      onkeydown={searchKeys}
    />
    {#if personal ? router.listQuery : exploring ? discovery.input : router.query}<button
        aria-label={t('header.clearSearch')}
        onclick={clear}
      >
        <X />
      </button>{#if exploring}<button onclick={submit} aria-label={placeholder}>↵</button
        >{/if}{:else if preferences.saved.keys.search}<kbd
        >{keyCaps(preferences.saved.keys.search).join(' + ')}</kbd
      >{/if}
  </div>
  {#if room.view && router.page !== 'together'}<button
      class={['company', { away: room.view.status !== 'in' }]}
      title={t('places.together')}
      aria-label={[
        t('places.together'),
        room.on && t('room.people', { n: people.length }),
        room.unread && t('room.chat.unread', { n: room.unread }),
      ]
        .filter(Boolean)
        .join('. ')}
      onclick={() => router.go('together')}
    >
      {#each people.slice(0, people.length > 4 ? 3 : 4) as person}<Face
          who={person}
          size={1.95}
        />{/each}
      {#if people.length > 4}<span>+{people.length - 3}</span>{/if}
      {#if room.unread}<b>{Math.min(room.unread, 99)}</b>{/if}
    </button>{/if}
  {#if !welcome || queue.items.length}<button
      class="queue"
      title={t('dialogs.queue.title')}
      aria-label={t('header.queued', { n: queue.items.length })}
      onclick={() => dialogs.show('queue')}
    >
      <ListVideo /><span>{t('header.queue')}</span>{#if queue.items.length}<b>{queue.items.length}</b>{/if}
    </button>{/if}
  {#if !welcome}<button
      class="open"
      onclick={chooseFile}
      title={t('actions.openFile')}
      aria-label={t('actions.openFile')}
    >
      <FolderOpen /><span>{t('actions.openFile')}</span>
    </button>{/if}
  <WindowButtons
    onclose={() => (preferences.dirty ? router.ask(() => win?.close(), { close: true }) : win?.close())}
  />
</header>
