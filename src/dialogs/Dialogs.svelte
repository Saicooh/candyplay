<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Component } from 'svelte'
  import { interrupted } from '../commands/playback.svelte'
  import { clock, episodeName, seasonName } from '../lib/format'
  import { dialogs, type DialogName } from '../state/dialogs.svelte'
  import AddFolder from './AddFolder.svelte'
  import Details from './Details.svelte'
  import MatchAnime from './MatchAnime.svelte'
  import EditEpisode from './EditEpisode.svelte'
  import FindMarks from './FindMarks.svelte'
  import ForgetFolder from './ForgetFolder.svelte'
  import Interrupted from './Interrupted.svelte'
  import LocateEpisode from './LocateEpisode.svelte'
  import Measure from './Measure.svelte'
  import OfflineFolder from './OfflineFolder.svelte'
  import OtherVersion from './OtherVersion.svelte'
  import Queue from './Queue.svelte'
  import RemoveEpisode from './RemoveEpisode.svelte'
  import RenameSeries from './RenameSeries.svelte'
  import RestoreHistory from './RestoreHistory.svelte'
  import SampleEpisode from './SampleEpisode.svelte'
  import SaveSettings from './SaveSettings.svelte'
  import SeasonTotal from './SeasonTotal.svelte'
  import Tracks from './Tracks.svelte'
  import Versions from './Versions.svelte'
  const views: Record<DialogName, Component> = {
    'Quitar carpeta': ForgetFolder,
    '¿Guardar los cambios?': SaveSettings,
    'Añadir carpeta': AddFolder,
    Ejemplo: SampleEpisode,
    'Pistas de la serie': Tracks,
    Detalles: Details,
    'Ficha e imágenes': MatchAnime,
    'Reproducción interrumpida': Interrupted,
    'Carpeta sin conexión': OfflineFolder,
    'Editar episodio': EditEpisode,
    'Localizar episodio': LocateEpisode,
    'Quitar episodio': RemoveEpisode,
    'Elegir versión': Versions,
    'Cambiar nombre': RenameSeries,
    'Episodios de la temporada': SeasonTotal,
    'Cola de reproducción': Queue,
    'Restaurar historial': RestoreHistory,
    'Introducción y créditos': FindMarks,
    'Seguir en otra versión': OtherVersion,
    'Ajustar la imagen a este equipo': Measure,
  }
  /** Diálogos que indican a qué episodio se refieren bajo el título. */
  const located: DialogName[] = [
    'Pistas de la serie',
    'Localizar episodio',
    'Editar episodio',
    'Quitar episodio',
    'Elegir versión',
    'Seguir en otra versión',
  ]
  let { name, media } = $derived(dialogs)
  let View = $derived(name && views[name])
</script>

<dialog
  bind:this={dialogs.element}
  aria-label={name}
  class={{
    large: name === 'Pistas de la serie' || name === 'Ficha e imágenes',
    picture: name === 'Detalles',
  }}
>
  {#if name && name !== 'Detalles'}
    <div class="dialog-title">
      <h2>
        {name === 'Reproducción interrumpida' ? 'El vídeo se detuvo en ' + clock(interrupted.at) : name}
      </h2>
      <button aria-label="Cerrar diálogo" class="icon" onclick={dialogs.close}><X /></button>
    </div>
    {#if media && !media.unsure && located.includes(name)}
      <p class="crumbs">
        {media.title}{media.season ? ' / ' + seasonName(media.season) : ''} / {episodeName(media)}
      </p>
    {/if}
  {/if}
  {#key dialogs.turn}<View />{/key}
</dialog>
