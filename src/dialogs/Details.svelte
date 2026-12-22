<script lang="ts">
  import { EyeOff, Play, X } from '@lucide/svelte'
  import { play } from '../commands/playback.svelte'
  import { demoDetails } from '../lib/example'
  import { files } from '../state/files.svelte'
  import { basename, clock, dirname, episodeName, seasonName } from '../lib/format'
  import { started } from '../lib/series'
  import { trackLabel } from '../lib/tracks'
  import Artwork from '../parts/Artwork.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { router } from '../state/router.svelte'
  import Defects from './Defects.svelte'
  let m = $derived(dialogs.media!)
  let demo = $derived(m.id < 0 && m.title === 'Frieren')
  let known = $derived(demo ? demoDetails[m.episode] : undefined)
  let info = $derived(files.of(m))
  let facts = $derived([
    m.duration ? clock(m.duration) : '',
    info?.height ? info.height + 'p' : '',
    ...(info?.tracks.filter((t) => t.type === 'audio').map(trackLabel) ?? []),
  ])
</script>

<div class="cover">
  {#if demo}<img src={m.episode === 7 ? '/art/ep35_2.jpg' : '/art/art3.jpg'} alt="" />
  {:else}<Artwork item={m} />{/if}
  <button aria-label="Cerrar diálogo" class="icon" onclick={dialogs.close}><X /></button>
</div>
<div class="text">
  <p class="crumbs">{m.title}{m.season ? ' / ' + seasonName(m.season) : ''} / {episodeName(m)}</p>
  <h2>{known?.title || basename(m.path)}</h2>
  {#if known?.text}<p>{known.text}</p>
  {:else}
    <p>{facts.filter(Boolean).join(' · ')}</p>
    <p>{dirname(m.path)}</p>
  {/if}
  <Defects {m} />
  <hr />
  <div class="actions end">
    {#if preferences.saved.spoilers && !started(m)}<button
        class="btn plain first"
        onclick={() => {
          router.revealed = router.revealed.filter((id) => id !== m.id)
          dialogs.close()
        }}
      >
        <EyeOff />Ocultar detalles
      </button>{/if}
    <button class="btn primary" onclick={() => play(m)}>
      <Play size={18} fill="currentColor" />{m.position && !m.watched ? 'Continuar' : 'Reproducir'}
    </button>
  </div>
</div>
