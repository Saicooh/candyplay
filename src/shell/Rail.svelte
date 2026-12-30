<script lang="ts">
  import {
    CalendarDays,
    Compass,
    Download,
    Folder,
    History,
    House,
    Library,
    ListChecks,
    Settings,
    Users,
  } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import { updates } from '../state/updates.svelte'
  const places = [
    { name: 'home', icon: House },
    { name: 'library', icon: Library },
    { name: 'lists', icon: ListChecks },
    { name: 'explore', icon: Compass },
    { name: 'calendar', icon: CalendarDays },
    { name: 'together', icon: Users },
    { name: 'folders', icon: Folder },
    { name: 'history', icon: History },
    { name: 'settings', icon: Settings },
  ] as const
  let here = $derived(
    router.page === 'identify'
      ? 'folders'
      : router.page === 'results' || (router.page === 'series' && router.query)
        ? 'library'
        : router.view,
  )
</script>

<nav>
  {#each places as { name, icon: Icon }}
    {#if name === 'settings' && updates.found}
      <button class="update" onclick={updates.offer} title={updates.status}>
        <Download />
        {updates.installation.percent === undefined
          ? t('updates.install')
          : t('settings.percent', { n: updates.installation.percent })}
      </button>
    {/if}
    <button
      class={[{ active: here === name }]}
      aria-current={here === name ? 'page' : undefined}
      onclick={() => router.go(name)}
    >
      <Icon fill={name === 'home' && here === name ? 'currentColor' : 'none'} />{t(`places.${name}`)}
      {#if name === 'together' && room.on}<i class={['live', { lost: room.view?.status === 'lost' }]}
        ></i>{/if}
    </button>
  {/each}
</nav>
