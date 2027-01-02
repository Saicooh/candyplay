<script lang="ts">
  import {
    Route,
    AudioLines,
    Split,
    CheckCheck,
    Hash,
    Image,
    ImageOff,
    Pause,
    Pencil,
    Play,
    ScanSearch,
    ListChecks,
  } from '@lucide/svelte'
  import { change, setCover } from '../commands/episodes'
  import { t } from '../lib/i18n'
  import { unwatched } from '../lib/series'
  import type { Series } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import Visibility from './Visibility.svelte'
  import Popup from './Popup.svelte'
  let { s }: { s: Series } = $props()
  let m = $derived(s.current)
  let paused = $derived(s.status === 'paused')
  let last = $derived(s.items.filter((e) => e.season === m.season).at(-1) ?? m)
</script>

<Popup title={s.title}>
  {#if !library.isHidden(s.title)}
    <button role="menuitem" onclick={() => dialogs.show('route', { m })}
      ><Route />{t('dialogs.route.title')}</button
    >
  {/if}
  {#if m.id > 0}
    {#if m.season}
      <button role="menuitem" onclick={() => dialogs.show('parts', { m })}>
        <Split />{t('dialogs.parts.title')}
      </button>
      <button role="menuitem" onclick={() => dialogs.show('activity', { m })}
        ><ListChecks />{t('dialogs.activity.title')}</button
      >
    {/if}
    <button role="menuitem" onclick={() => dialogs.show('match', { m })}>
      <ScanSearch />{t('dialogs.match.title')}
    </button>
  {/if}
  {#if unwatched(s.items, last).length}
    <button role="menuitem" onclick={() => dialogs.show('watched', { m: last })}>
      <CheckCheck />{t('menus.seasonWatched')}
    </button>
  {/if}
  {#if s.status !== 'finished'}
    <button role="menuitem" onclick={() => change(m.id, { action: 'pause', on: !paused })}>
      {#if paused}<Play />{t('menus.unpause')}{:else}<Pause />{t('menus.pause')}{/if}
    </button>
  {/if}
  <button role="menuitem" onclick={() => dialogs.show('seasonTotal', { m })}>
    <Hash />{t('dialogs.seasonTotal.title')}
  </button>
  <button role="menuitem" onclick={() => dialogs.show('marks', { m })}>
    <AudioLines />{t('dialogs.marks.title')}
  </button>
  <button role="menuitem" onclick={() => setCover(m)}><Image />{t('menus.cover')}</button>
  {#if library.coverOf(s.title)}
    <button role="menuitem" onclick={() => setCover(m, true)}><ImageOff />{t('menus.clearCover')}</button
    >
  {/if}
  <button role="menuitem" class="calm" onclick={() => dialogs.show('rename', { m })}>
    <Pencil />{t('dialogs.rename.title')}
  </button>
  <Visibility title={s.title} />
</Popup>
