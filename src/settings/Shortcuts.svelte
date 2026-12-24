<script lang="ts">
  import { ChevronDown, Pencil, Search, SearchX, X } from '@lucide/svelte'
  import { keyCaps, keyName, shortcuts, type Shortcut } from '../lib/shortcuts'
  import { key as normalize } from '../lib/titles'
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
  function group(s: Shortcut) {
    if (s.where === 'Biblioteca') return 'Biblioteca'
    if (['intro', 'marks', 'phrase', 'again', 'tracks'].includes(s.id)) return 'Pistas y escenas'
    if (['smooth', 'compare', 'scale', 'full', 'float', 'shot', 'defect'].includes(s.id))
      return 'Imagen y ventana'
    if (['time', 'hide', 'diagnosis', 'help', 'quit'].includes(s.id)) return 'Otros controles'
    return 'Reproducción'
  }
  let groups = $derived.by(() => {
    const q = normalize(filter) || filter.trim()
    const result = new Map<string, Shortcut[]>()
    for (const s of shortcuts) {
      const title = group(s)
      const keys = keyCaps(prefs.keys[s.id]).join(' + ')
      if (
        q &&
        !keys.includes(q) &&
        ![s.name, title, s.where, keys].some((term) => normalize(term).includes(q))
      )
        continue
      if (!result.has(title)) result.set(title, [])
      result.get(title)!.push(s)
    }
    return [...result]
  })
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
      placeholder="Buscar acción o tecla"
      onkeydown={(event) => {
        if (event.key === 'Escape' && filter) {
          event.preventDefault()
          filter = ''
        }
      }}
      onfocus={() => (editing = '')}
      bind:value={filter}
    />
    {#if filter}<button class="icon" aria-label="Limpiar filtro" onclick={() => (filter = '')}
        ><X size={16} /></button
      >{/if}
  </div>
</div>
{#each groups as [title, listed] (title)}
  <details
    class="fold shortcuts"
    open={!!filter.trim() || title === 'Biblioteca' || title === 'Reproducción'}
    ontoggle={(e) => {
      if (!e.currentTarget.open && listed.some((s) => s.id === editing)) editing = ''
    }}
  >
    <summary>{title}<small>{listed.length}</small><ChevronDown /></summary>
    <div class="keys" role="table" aria-label={title}>
      {#each listed as s (s.id)}
        <div role="row" class={[{ editing: editing === s.id }]}>
          <span role="cell">
            {s.name}{s.id === 'back' || s.id === 'forward' ? ` ${prefs.seek} segundos` : ''}
          </span>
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
          <span role="cell"
            ><button
              class="icon"
              aria-label={editing === s.id ? 'Cancelar' : 'Cambiar la tecla de ' + s.name}
              onclick={() => {
                editing = editing === s.id ? '' : s.id
                clash = undefined
              }}
            >
              {#if editing === s.id}<X />{:else}<Pencil size={18} />{/if}
            </button></span
          >
        </div>
      {/each}
    </div>
  </details>
{:else}
  <div class="empty">
    <SearchX />
    <h2>Ninguna acción coincide con «{filter}»</h2>
    <button class="btn" onclick={() => (filter = '')}>Ver todos los atajos</button>
  </div>
{/each}
