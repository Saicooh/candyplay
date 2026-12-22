<script lang="ts">
  import { preferred } from '../lib/tracks'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  import Toggle from './Toggle.svelte'
  const colors = { '#ffffff': 'Blanco', '#ffe45c': 'Amarillo', '#9fe8ff': 'Celeste', '#ffc2d8': 'Rosa' }
  const edges = {
    '#000000': 'Negro',
    '#3a2233': 'Ciruela',
    '#1b2a4a': 'Azul oscuro',
    '#ffffff': 'Blanco',
  }
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
</script>

<div class="settings-layout">
  <section>
    <h2>Pista preferida</h2>
    <select class="wide" aria-label="Pista preferida" bind:value={prefs.subs}>
      {#each Object.entries(preferred) as [v, n]}<option value={v}>
          {v === 'auto' ? n : n + ' completo'}
        </option>{/each}<option value="no">Desactivados</option>
    </select>
    <Toggle
      name="subtitleStyle"
      title="Respetar el estilo original"
      note="Conserva la posición y el diseño de las pistas ASS."
    />
    <hr />
    <h2>{prefs.subtitleStyle ? 'Subtítulos sin estilo propio' : 'Estilo de los subtítulos'}</h2>
    <label>
      Tamaño<select bind:value={prefs.subtitleSize}>
        {#each [40, 50, 60, 70] as s, i}<option value={s}>
            {['Pequeño', 'Mediano', 'Grande', 'Muy grande'][i]}
          </option>{/each}
      </select>
    </label>
    <label>
      Color<select bind:value={prefs.subtitleColor}>
        {#each Object.entries(colors) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <label>
      Borde<select bind:value={prefs.subtitleBorder} disabled={prefs.subtitleBack}>
        {#each Object.entries(edges) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
  </section>
  <section>
    <h2>Vista previa</h2>
    <PlayerPreview {prefs} {skin} image="/art/ep35_8.jpg" bar={false} />
    <label>
      Fondo del texto<input type="checkbox" role="switch" bind:checked={prefs.subtitleBack} />
    </label>
  </section>
</div>
