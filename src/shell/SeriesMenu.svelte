<script lang="ts">
  import {
    AudioLines,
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
  import type { Series } from '../lib/types'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import Visibility from './Visibility.svelte'
  import Popup from './Popup.svelte'
  let { s }: { s: Series } = $props()
  let m = $derived(s.current)
  let paused = $derived(s.status === 'paused')
</script>

<Popup title={s.title}>
  {#if m.id > 0}
    {#if m.season}
      <button role="menuitem" onclick={() => dialogs.show('activity', { m })}
        ><ListChecks />{t('dialogs.activity.title')}</button
      >
    {/if}
    <button role="menuitem" onclick={() => dialogs.show('match', { m })}>
      <ScanSearch />{t('dialogs.match.title')}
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
