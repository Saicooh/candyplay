<script lang="ts">
  import { EyeOff, FolderOpen, Play, X } from '@lucide/svelte'
  import { chooseFile } from '../commands/open'
  import { native } from '../state/native'
  import { play } from '../commands/playback.svelte'
  import { artwork } from '../state/artwork.svelte'
  import { files } from '../state/files.svelte'
  import { basename, clock, dirname, episodeName, seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { trackLabel } from '../lib/tracks'
  import Still from '../parts/Still.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Defects from './Defects.svelte'
  let m = $derived(dialogs.media!)
  let known = $derived(artwork.detail(m))
  let info = $derived(files.of(m))
  let facts = $derived([
    m.duration ? clock(m.duration) : '',
    info?.height ? info.height + 'p' : '',
    ...(info?.tracks.filter((t) => t.type === 'audio').map(trackLabel) ?? []),
  ])
</script>

<div class="cover">
  <Still {m} large hidden={router.hidden(m)} />
  <button aria-label={t('dialogs.close')} class="icon" onclick={dialogs.close}><X /></button>
</div>
<div class="text">
  <p class="crumbs">{m.title}{m.season ? ' / ' + seasonName(m.season) : ''} / {episodeName(m)}</p>
  <h2>{known?.title || episodeName(m)}</h2>
  {#if known?.text}<p>{known.text}</p>
  {/if}
  <p class="metadata">
    {#each facts.filter(Boolean) as fact}<span>{fact}</span>{/each}
  </p>
  {#if m.id > 0}<p title={dirname(m.path)}>{basename(m.path)}</p>{/if}
  <Defects {m} />
  <hr />
  <div class="actions end">
    {#if preferences.saved.spoilers && !library.reached(m)}<button
        class="btn plain first"
        onclick={() => {
          router.revealed = router.revealed.filter((id) => id !== m.id)
          dialogs.close()
        }}
      >
        <EyeOff />{t('dialogs.details.hide')}
      </button>{/if}
    {#if m.sample}
      <button class={['btn', { primary: !native }]} onclick={dialogs.close}
        >{t('dialogs.sample.explore')}</button
      >
      {#if native}
        <button class="btn primary" onclick={chooseFile}><FolderOpen />{t('actions.openFile')}</button>
      {/if}
    {:else}
      <button class="btn primary" onclick={() => play(m)}>
        <Play size={18} fill="currentColor" />{t(
          m.position && !m.watched ? 'actions.resume' : 'actions.play',
        )}
      </button>
    {/if}
  </div>
</div>
