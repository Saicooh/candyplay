<script lang="ts">
  import {
    Captions,
    CheckCheck,
    CheckCircle2,
    Eye,
    Files,
    FolderOpen,
    FolderSearch,
    HatGlasses,
    ListMinus,
    ListPlus,
    Pencil,
    Play,
    Search,
    Tag,
    TimerReset,
    Trash2,
    Users,
  } from '@lucide/svelte'
  import { change, changeTracks, details, identify, locate, reveal } from '../commands/episodes'
  import { play } from '../commands/playback.svelte'
  import { watchTogether } from '../commands/room.svelte'
  import { basename, episodeTitle, seen } from '../lib/format'
  import { t } from '../lib/i18n'
  import { unwatched } from '../lib/series'
  import type { Media } from '../lib/types'
  import { dialogs, menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { queue } from '../state/queue.svelte'
  import { router } from '../state/router.svelte'
  import Visibility from './Visibility.svelte'
  import Popup from './Popup.svelte'
  let { m }: { m: Media } = $props()
  let lost = $derived(library.unavailable(m))
  let queued = $derived(queue.has(m))
  let earlier = $derived(unwatched(library.ownerOf(m)?.items ?? [], m).some((e) => e.id !== m.id))
  function toggleQueue() {
    if (queued) queue.remove(m.id)
    else queue.add(m)
    menu.close()
  }
</script>

<Popup title={m.unsure ? basename(m.path) : episodeTitle(m)}>
  {#if !lost}
    <button role="menuitem" onclick={() => play(m, { restart: true })}>
      <Play />{m.position && !m.watched ? t('menus.playFromStart') : t('actions.play')}
    </button>
    {#if !m.unsure}
      <button role="menuitem" onclick={() => watchTogether(m)}>
        <Users />{t('menus.together')}
      </button>
      <button role="menuitem" onclick={toggleQueue}>
        {#if queued}<ListMinus />{t('menus.unqueue')}{:else}<ListPlus />{t('menus.queue')}{/if}
      </button>
    {/if}
    <button role="menuitem" onclick={() => play(m, { hidden: true })}>
      <HatGlasses />{t('menus.playPrivately')}
    </button>
    {#if !m.unsure}
      {#if m.variants}
        <button role="menuitem" onclick={() => dialogs.show('versions', { m })}>
          <Files />{t('dialogs.versions.title')}
        </button>
      {/if}
      <button role="menuitem" onclick={() => changeTracks(m)}><Captions />{t('actions.tracks')}</button>
      <button role="menuitem" onclick={() => details(m)}>
        <Eye />{router.hidden(m) ? t('actions.reveal') : t('menus.details')}
      </button>
    {/if}
  {/if}
  {#if !m.unsure}
    {#if m.id > 0 && m.season && m.episode && preferences.saved.episodeTags}
      <button role="menuitem" onclick={() => dialogs.show('episodeTag', { m })}>
        <Tag />{t('dialogs.episodeTag.title')}
      </button>
    {/if}
    <button role="menuitem" onclick={() => change(m.id, { action: m.watched ? 'reset' : 'watched' })}>
      <CheckCircle2 />{m.watched ? t('menus.markPending') : t('menus.markWatched')}
    </button>
    {#if earlier}
      <button role="menuitem" onclick={() => dialogs.show('watched', { m })}>
        <CheckCheck />{t('menus.watchedThrough')}
      </button>
    {/if}
  {/if}
  {#if router.page === 'history' && seen(m)}
    <button role="menuitem" onclick={() => change(m.id, { action: 'unlist' })}>
      <TimerReset />{t('menus.unlist')}
    </button>
  {/if}
  {#if !lost}<button role="menuitem" onclick={() => reveal(m.id)}>
      <FolderOpen />{t('menus.showFile')}
    </button>{/if}
  {#if m.unsure}
    <button role="menuitem" onclick={() => identify(m)}><Search />{t('actions.identify')}</button>
  {:else}
    <button role="menuitem" onclick={() => dialogs.show('edit', { m })}>
      <Pencil />{t('menus.edit')}
    </button>
    <button role="menuitem" onclick={() => locate(m)}><FolderSearch />{t('menus.locate')}</button>
  {/if}
  <button role="menuitem" onclick={() => dialogs.show('remove', { m })}>
    <Trash2 />{t('menus.remove')}
  </button>
  {#if !m.unsure && (router.page === 'library' || router.page === 'home')}
    <Visibility title={m.title} />
  {/if}
</Popup>
