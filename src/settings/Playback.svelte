<script lang="ts">
  import { ChevronDown, Keyboard, SlidersHorizontal } from '@lucide/svelte'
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
    <Toggle name="resume" title="Reanudar donde lo dejé" />
    <Toggle
      name="autoNext"
      title="Reproducir el siguiente episodio"
      note="Tras una cuenta atrás de 8 segundos."
    />
    <Toggle name="skipIntro" title="Ofrecer saltar introducción y créditos" />
    <Toggle
      name="spoilers"
      title="Ocultar spoilers"
      note="Esconde los títulos y las imágenes de episodios pendientes."
    />
    <Toggle name="fullscreen" title="Iniciar en pantalla completa" />
    <Toggle name="remember" title="Recordar ajustes por serie" note="Audio, subtítulos e imagen." />
    <details class="fold">
      <summary><Keyboard />Teclado y accesibilidad<ChevronDown /></summary>
      <label>
        Avanzar o retroceder<select bind:value={prefs.seek}>
          {#each [5, 10, 15, 30, 60] as n}<option value={n}>{n} segundos</option>{/each}
        </select>
      </label>
      <label>
        Teclas anterior y siguiente<select bind:value={prefs.mediaKeys}>
          <option value="episode">Cambiar de episodio</option>
          <option value="seek">Saltar {prefs.seek} segundos</option>
          <option value="off">Desactivadas</option>
        </select>
      </label>
      <Toggle name="announce" title="Anunciar cambios" note="Requiere un lector de pantalla activo." />
    </details>
  </section>
  <section>
    <h2>Imagen y sonido</h2>
    <label>
      Audio preferido<select bind:value={prefs.audio}>
        {#each Object.entries(preferred) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <label>
      Volumen inicial<span class="range">
        <input type="range" bind:value={prefs.volume} max="100" min="0" />{prefs.volume} %
      </span>
    </label>
    <label>
      Velocidad<select bind:value={prefs.speed}>
        {#each [0.75, 1, 1.25, 1.5, 1.75, 2] as n}<option value={n}>
            {String(n).replace('.', ',')}×
          </option>{/each}
      </select>
    </label>
    <label>
      Modo de imagen<select bind:value={prefs.smooth}>
        <option value={false}>Original</option><option value={true}>Fluido</option>
      </select>
    </label>
    <label>
      Miniaturas<select bind:value={prefs.thumbs}>
        <option value="local">Solo archivos locales</option>
        <option value="always">También en red</option>
        <option value="never">Nunca</option>
      </select>
    </label>
    <div class="described line">
      <span>
        Recomendar ajustes de imagen
        {#if equipment.changed}<small>Cambió la pantalla o la tarjeta gráfica.</small>
        {:else if equipment.measured}<small>Probado en {describe(equipment.measured)}.</small>{/if}
      </span>
      <button class="btn outline" onclick={() => dialogs.show('Ajustar la imagen a este equipo')}>
        {equipment.measured ? 'Repetir' : 'Probar'}
      </button>
    </div>
    <details class="fold">
      <summary><SlidersHorizontal />Escalado y fluidez<ChevronDown /></summary>
      <label>
        <span>Escalado<small>Mejora las líneas en 480p y 720p.</small></span>
        <select bind:value={prefs.scale}>
          {#each Object.entries(scales) as [v, n]}<option value={v}>{n}</option>{/each}
        </select>
      </label>
      <p>
        El modo Fluido suaviza el movimiento. Compara los últimos 10 segundos con
        <kbd>{keyCaps(prefs.keys.compare).join(' + ') || 'Más opciones → Fluidez'}</kbd>.
      </p>
    </details>
  </section>
</div>
