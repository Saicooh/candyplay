<script lang="ts">
  import { Info, Pencil, Search, SearchX, X } from '@lucide/svelte'
  import { keyCaps, keyName, shortcuts, type Shortcut } from '../lib/shortcuts'
  import { preferences } from '../state/preferences.svelte'
  /** Acción que espera una tecla nueva. */
  let { editing = $bindable() }: { editing: string } = $props()
  let prefs = $derived(preferences.draft!)
  let filter = $state('')
  /** La tecla elegida ya se usa en otra acción. Se olvida al cambiar de acción. */
  let clash = $derived.by<{ key: string; other: Shortcut } | undefined>(() => {
    void editing
    return undefined
  })
  let listed = $derived(
    shortcuts.filter((s) => s.name.toLowerCase().includes(filter.trim().toLowerCase())),
  )
  function assign(id: string, key: string) {
    const where = shortcuts.find((s) => s.id === id)!.where
    const other = shortcuts.find((s) => s.id !== id && s.where === where && prefs.keys[s.id] === key)
    if (other && !clash) {
      clash = { key, other }
      return
    }
    if (other) prefs.keys[other.id] = ''
    prefs.keys[id] = key
    editing = ''
    clash = undefined
  }
  function capture(e: KeyboardEvent) {
    if (!editing) return
    e.stopPropagation()
    if (e.key === 'Escape') {
      e.preventDefault()
      editing = ''
      return
    }
    if (clash) return
    // Tab e Intro recorren y activan los controles del reproductor.
    if (e.key === 'Tab' || e.key === 'Enter') return
    e.preventDefault()
    const key = keyName(e)
    if (key) assign(editing, key)
  }
</script>

<svelte:window onkeydowncapture={capture} />
<div class="heading keys-title">
  <h2>Atajos de teclado</h2>
  <div class="finder">
    <Search size={18} /><input
      aria-label="Buscar una acción"
      placeholder="Buscar una acción"
      bind:value={filter}
    />
  </div>
</div>
<div class="keys" role="table" aria-label="Atajos de teclado">
  <div role="row" class="keys-head">
    <span role="columnheader">Acción</span><span role="columnheader">Dónde funciona</span><span
      role="columnheader"
    >
      Teclas
    </span>
  </div>
  {#each listed as s (s.id)}
    <div role="row" class={[{ editing: editing === s.id }]}>
      <span role="cell">
        {s.name}{s.id === 'back' || s.id === 'forward' ? ` ${prefs.seek} segundos` : ''}
      </span>
      <span role="cell">{s.where}</span>
      <span role="cell" class="caps">
        {#if editing === s.id && clash}
          <em>{keyCaps(clash.key).join(' + ')} ya se usa en «{clash.other.name}».</em>
          <button class="btn" onclick={() => assign(s.id, clash!.key)}>Reemplazar</button>
        {:else if editing === s.id}<em>Pulsa la nueva tecla…</em>
        {:else}
          {#each keyCaps(prefs.keys[s.id]) as cap, i}{#if i}<i>+</i>{/if}<kbd>{cap}</kbd>{:else}<em>
              Sin tecla
            </em>{/each}
        {/if}
      </span>
      <button
        class="icon"
        aria-label={editing === s.id ? 'Cancelar' : 'Cambiar la tecla de ' + s.name}
        onclick={() => {
          editing = editing === s.id ? '' : s.id
          clash = undefined
        }}
      >
        {#if editing === s.id}<X />{:else}<Pencil size={18} />{/if}
      </button>
    </div>
  {:else}<div class="empty">
      <SearchX />
      <h2>Ninguna acción coincide con «{filter}»</h2>
    </div>{/each}
  <p class="keys-note">
    <Info size={17} />Si un botón tiene el foco, Espacio activa ese botón. Tab recorre los controles y
    Esc cierra el panel activo.
  </p>
</div>
