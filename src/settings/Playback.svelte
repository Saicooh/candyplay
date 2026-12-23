<script lang="ts">
  import { Moon } from '@lucide/svelte'
  import { equipment } from '../commands/measure.svelte'
  import { describe, scales } from '../lib/picture'
  import { keyCaps } from '../lib/shortcuts'
  import { preferred } from '../lib/tracks'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import Toggle from './Toggle.svelte'
  let prefs = $derived(preferences.draft!)
  equipment.look()
</script>

<div class="settings-layout even">
  <section>
    <h2>Episodios</h2>
    <Toggle
      name="resume"
      title="Reanudar donde lo dejé"
      note="Guarda la posición al salir del episodio."
    />
    <Toggle
      name="autoNext"
      title="Reproducir el siguiente episodio"
      note="Muestra una cuenta atrás de 8 segundos."
    />
    <Toggle
      name="skipIntro"
      title="Ofrecer saltar introducción y créditos"
      note="Con los capítulos del archivo, tus marcas o lo encontrado por el sonido."
    />
    <Toggle
      name="spoilers"
      title="Ocultar spoilers"
      note="Oculta nombres e imágenes de episodios pendientes."
    />
    <Toggle
      name="fullscreen"
      title="Iniciar en pantalla completa"
      note="Al abrir un episodio desde la biblioteca."
    />
    <Toggle
      name="announce"
      title="Leer en voz alta lo que cambia"
      note="Para lectores de pantalla. Se activa solo si ya hay uno abierto."
    />
  </section>
  <section>
    <h2>Imagen y sonido</h2>
    <label>
      Modo de imagen<select bind:value={prefs.smooth}>
        <option value={false}>Original</option><option value={true}>Fluido</option>
      </select>
    </label>
    <label class="described">
      <span>Escalado de vídeos pequeños<small>Mejora las líneas en 480p y 720p.</small></span>
      <select bind:value={prefs.scale}>
        {#each Object.entries(scales) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <div class="described line">
      <span>
        Ajustar la imagen a este equipo<small>
          {#if equipment.changed}La pantalla o la tarjeta gráfica ha cambiado. Conviene repetir la
            prueba.
          {:else if equipment.measured}Probado en {describe(equipment.measured)}.
          {:else}Prueba la tarjeta gráfica y recomienda los dos ajustes de arriba.{/if}
        </small>
      </span>
      <button class="btn outline" onclick={() => dialogs.show('Ajustar la imagen a este equipo')}>
        {equipment.measured ? 'Repetir' : 'Probar'}
      </button>
    </div>
    <label>
      Velocidad<select bind:value={prefs.speed}>
        {#each [0.75, 1, 1.25, 1.5, 1.75, 2] as n}<option value={n}>
            {String(n).replace('.', ',')}×
          </option>{/each}
      </select>
    </label>
    <label>
      Audio preferido<select bind:value={prefs.audio}>
        {#each Object.entries(preferred) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <label>
      Salto hacia delante y atrás<select bind:value={prefs.seek}>
        {#each [5, 10, 15, 30, 60] as n}<option value={n}>{n} segundos</option>{/each}
      </select>
    </label>
    <label>
      Teclas multimedia de siguiente y anterior<select bind:value={prefs.mediaKeys}>
        <option value="episode">Cambian de episodio</option>
        <option value="seek">Saltan {prefs.seek} segundos</option>
        <option value="off">No hacen nada</option>
      </select>
    </label>
    <label>
      Miniaturas en la línea de tiempo<select bind:value={prefs.thumbs}>
        <option value="local">Con archivos de este equipo</option>
        <option value="always">También con archivos en red</option>
        <option value="never">Nunca</option>
      </select>
    </label>
    <label>
      Volumen inicial<span class="range">
        <input type="range" bind:value={prefs.volume} max="100" min="0" />{prefs.volume} %
      </span>
    </label>
    <Toggle
      name="remember"
      title="Recordar ajustes por serie"
      note="Pistas, modo de imagen y escalado. Puedes cambiarlos durante el episodio."
    />
    <div class="hint">
      <Moon />
      <p>
        Fluido usa la interpolación de mpv. Pulsa <kbd>
          {keyCaps(prefs.keys.compare).join(' + ') || 'Más opciones'}
        </kbd> durante un vídeo para comparar los últimos diez segundos en los dos modos.
      </p>
    </div>
  </section>
</div>
