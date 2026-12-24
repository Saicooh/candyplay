<script lang="ts">
  import { Check, ChevronRight, Monitor, Moon, Settings2, Sun } from '@lucide/svelte'
  import { accents, skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { onskins, oncontrols }: { onskins: () => void; oncontrols: () => void } = $props()
  const modes = [
    { v: 'light', icon: Sun, t: 'Claro' },
    { v: 'dark', icon: Moon, t: 'Oscuro' },
    { v: 'system', icon: Monitor, t: 'Sistema' },
  ]
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
</script>

<div class="settings-layout">
  <section>
    <h2>Tema</h2>
    <div class="modes">
      {#each modes as m}
        <button
          class={['btn outline', { primary: prefs.theme === m.v }]}
          aria-pressed={prefs.theme === m.v}
          onclick={() => (prefs.theme = m.v)}
        >
          <m.icon size={18} />{m.t}
        </button>
      {/each}
    </div>
    <hr />
    <h2>Estilo del reproductor</h2>
    <label>
      Usar el mismo tema<input type="checkbox" role="switch" bind:checked={prefs.skinAuto} />
    </label>
    <button class="chooser" disabled={prefs.skinAuto} onclick={onskins}>
      {#if skin === 'sakura'}<Sun size={18} />{:else}<Moon size={18} />{/if}{skins[skin]}<ChevronRight
        size={18}
      />
    </button>
    <hr />
    <div class="field">
      Color de acento
      <div class="colors">
        {#each accents as a, i}<button
            class={[{ chosen: a === prefs.accent }]}
            style:background={a}
            aria-label={['Rosa', 'Violeta', 'Azul', 'Turquesa', 'Naranja'][i]}
            aria-pressed={a === prefs.accent}
            onclick={() => (prefs.accent = a)}
          >
            {#if a === prefs.accent}<Check size={16} />{/if}
          </button>{/each}
      </div>
    </div>
    <label>
      Tamaño de los controles<select bind:value={prefs.size}>
        {#each [85, 100, 115] as s, i}<option value={s}>
            {['Pequeño', 'Mediano', 'Grande'][i]}
          </option>{/each}
      </select>
    </label>
  </section>
  <section>
    <div class="field group">
      <h2>Vista previa</h2>
      {skins[skin]}
    </div>
    <PlayerPreview {prefs} {skin} />
    <div class="field under">
      <label>
        Ocultar controles tras<select bind:value={prefs.hide}>
          {#each [1, 2, 3, 5, 8] as n}<option value={n}>
              {n}
              {n === 1 ? 'segundo' : 'segundos'}
            </option>{/each}
        </select>
      </label><button class="btn" onclick={oncontrols}>
        <Settings2 />Personalizar controles
      </button>
    </div>
  </section>
</div>
