<script lang="ts">
  import { onMount } from 'svelte'
  import EpisodeAlerts from './parts/EpisodeAlerts.svelte'
  import { shortcut } from './commands/keys'
  import { start } from './commands/open'
  import { playback } from './commands/playback.svelte'
  import { watchRoom } from './commands/room.svelte'
  import Dialogs from './dialogs/Dialogs.svelte'
  import { locale, t } from './lib/i18n'
  import FoldersPage from './pages/FoldersPage.svelte'
  import HistoryPage from './pages/HistoryPage.svelte'
  import HomePage from './pages/HomePage.svelte'
  import ExplorePage from './pages/ExplorePage.svelte'
  import CalendarPage from './pages/CalendarPage.svelte'
  import { discovery } from './discovery/state.svelte'
  import IdentifyManyPage from './pages/IdentifyManyPage.svelte'
  import IdentifyPage from './pages/IdentifyPage.svelte'
  import LibraryPage from './pages/LibraryPage.svelte'
  import ListsPage from './pages/ListsPage.svelte'
  import ResultsPage from './pages/ResultsPage.svelte'
  import SeriesPage from './pages/SeriesPage.svelte'
  import TogetherPage from './pages/TogetherPage.svelte'
  import WelcomePage from './pages/WelcomePage.svelte'
  import Preferences from './settings/Preferences.svelte'
  import EpisodeMenu from './shell/EpisodeMenu.svelte'
  import Header from './shell/Header.svelte'
  import QuickUpdate from './shell/QuickUpdate.svelte'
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
  $effect(() => preferences.persist())
  $effect(() => localStorage.setItem('layout', router.listing ? 'list' : 'grid'))
  $effect(() => localStorage.setItem('episodeLayout', router.slim ? 'list' : 'grid'))
  // Keep the queue across the reload triggered by a language change.
  $effect(() => sessionStorage.setItem('queue', JSON.stringify(queue.ids)))
  watchRoom()
  onMount(start)
  onMount(discovery.mount)
  $effect(() => {
    if (playback.active) return
    const pending = lists.filter(
      (list) => (list.issue || preferences.saved.manualSync) && list.pending.length,
    )
    if (pending.length) {
      const service = new Intl.ListFormat(locale).format(pending.map((list) => list.name))
      notices.show(t('tracking.review', { service }))
    }
  })
  $effect(() => {
    const focus = router.active?.items.find((m) => m.season === router.season)
    void artwork.sync(library.series, focus, preferences.saved.metadata && !library.sample)
  })
</script>

<svelte:window
  oncontextmenu={(event) => {
    if (!(event.target instanceof Element && event.target.matches(':read-write'))) {
      event.preventDefault()
    }
  }}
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
    <EpisodeAlerts />
    {#if router.identifying}
      {#key router.identifying}
        {#if router.identifying.many}<IdentifyManyPage many={router.identifying.many} />
        {:else}<IdentifyPage {...router.identifying} />{/if}
      {/key}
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
    {:else if router.page === 'together'}
      <TogetherPage />
    {:else if library.starting && !library.db.items.length}
      <div role="status" aria-label={t('app.loading')} class="skeleton startup">
        <div class="hero banner"></div>
        <i></i>
      </div>
    {:else if router.page === 'home'}
      <QuickUpdate />
      {#if library.db.items.length}<HomePage />{:else}<WelcomePage />{/if}
    {:else if router.page === 'lists'}
      <ListsPage />
    {:else if router.page === 'explore'}
      <ExplorePage />
    {:else if router.page === 'calendar'}
      <CalendarPage />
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
  .startup .hero {
    background: var(--placeholder);
  }
  .startup i {
    width: 12rem;
    height: 1.5rem;
    margin-top: 2rem;
  }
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
    animation: loading-video 0.24s ease-out 0.45s backwards;
  }
  @keyframes loading-video {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .video-background span {
      animation-duration: 0s;
    }
  }
</style>
