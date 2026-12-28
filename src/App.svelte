<script lang="ts">
  import { onMount } from 'svelte'
  import { shortcut } from './commands/keys'
  import { start } from './commands/open'
  import { playback } from './commands/playback.svelte'
  import Dialogs from './dialogs/Dialogs.svelte'
  import { t } from './lib/i18n'
  import FoldersPage from './pages/FoldersPage.svelte'
  import HistoryPage from './pages/HistoryPage.svelte'
  import IdentifyPage from './pages/IdentifyPage.svelte'
  import LibraryPage from './pages/LibraryPage.svelte'
  import ResultsPage from './pages/ResultsPage.svelte'
  import SeriesPage from './pages/SeriesPage.svelte'
  import WelcomePage from './pages/WelcomePage.svelte'
  import Preferences from './settings/Preferences.svelte'
  import EpisodeMenu from './shell/EpisodeMenu.svelte'
  import Header from './shell/Header.svelte'
  import Rail from './shell/Rail.svelte'
  import SeriesMenu from './shell/SeriesMenu.svelte'
  import Toast from './shell/Toast.svelte'
  import { menu } from './state/dialogs.svelte'
  import { artwork } from './state/artwork.svelte'
  import { library } from './state/library.svelte'
  import { lists } from './state/tracking.svelte'
  import { notices } from './state/notices.svelte'
  import { preferences } from './state/preferences.svelte'
  import { queue } from './state/queue.svelte'
  import { router } from './state/router.svelte'
  $effect(() => localStorage.setItem('prefs', JSON.stringify(preferences.saved)))
  $effect(() => localStorage.setItem('layout', router.listing ? 'list' : 'grid'))
  // Para conservarla cuando la ventana se recarga al cambiar de idioma
  $effect(() => sessionStorage.setItem('queue', JSON.stringify(queue.ids)))
  onMount(start)
  $effect(() => {
    if (playback.active) return
    const pending = lists.filter((list) => list.issue && list.pending.length)
    if (pending.length)
      notices.show(t('tracking.review', { service: pending.map((list) => list.name).join(' · ') }))
  })
  $effect(() => {
    const focus = router.active?.items.find((m) => m.season === router.season)
    void artwork.sync(library.series, focus, preferences.saved.metadata && !library.sample)
  })
</script>

<svelte:window
  onkeydown={(event) => {
    if (!playback.active) shortcut(event)
  }}
  onresize={() => {
    menu.close()
    router.resized()
  }}
  onpointerdown={(e) => {
    const on = e.target as Element
    if (router.drawer && !on.closest('nav,.burger')) router.drawer = false
    if (menu.shown && !on.closest('.popup')) menu.close()
  }}
/>
<div
  inert={playback.active}
  class={['shell', { light: preferences.light, drawer: router.drawer }]}
  style:--pink={preferences.look.accent}
>
  <Header />
  <Rail />
  <main
    bind:this={router.body}
    inert={router.drawer}
    class={{ details: router.page === 'series' }}
    onscroll={menu.close}
  >
    {#if router.identifying}
      {#key router.identifying}<IdentifyPage {...router.identifying} />{/key}
    {:else if router.active}
      <SeriesPage series={router.active} />
    {:else if router.page === 'results'}
      <ResultsPage />
    {:else if router.page === 'settings'}
      <Preferences />
    {:else if router.page === 'folders'}
      <FoldersPage />
    {:else if router.page === 'history'}
      <HistoryPage />
    {:else if router.page === 'home' && !library.db.items.length}
      <WelcomePage />
    {:else}
      <LibraryPage />
    {/if}
  </main>
  {#if menu.media}<EpisodeMenu m={menu.media} />{:else if menu.series}<SeriesMenu s={menu.series} />{/if}
  <Dialogs />
  <Toast />
</div>
{#if playback.active}
  <div class="video-background" role="status">
    <span><img src="/candy.svg" alt="" width="40" />{t('app.opening')}</span>
  </div>
{/if}

<style>
  .video-background {
    position: fixed;
    inset: 0;
    z-index: 100;
    background: #000;
    display: grid;
    place-items: center;
  }
  .video-background span {
    display: grid;
    justify-items: center;
    gap: 0.75rem;
    color: #eeeef3;
    animation: loading-video 0s 0.45s backwards;
  }
  @keyframes loading-video {
    from {
      visibility: hidden;
    }
    to {
      visibility: visible;
    }
  }
</style>
