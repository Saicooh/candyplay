<script lang="ts">
  import { Eye, EyeOff, Trash2, Undo2 } from '@lucide/svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'

  let saved = $derived(preferences.tokenSource === 'saved')
  let pending = $derived(preferences.tokenDraft !== undefined)
  let removing = $derived(preferences.tokenDraft === null)
  let revealed = $state<string>()
  let visible = $derived(revealed !== undefined)
  let turn = 0

  function hide() {
    turn++
    revealed = undefined
  }
  async function toggle() {
    if (visible) return hide()
    if (pending || !saved) {
      revealed = ''
      return
    }
    // La ficha de ajustes solo recibe el estado. Pedimos el valor al pulsar el ojo.
    const request = ++turn
    try {
      const value = await invoke<string>('reveal_tmdb_token')
      if (request === turn) revealed = value
    } catch (e) {
      if (request === turn) notices.fail(e)
    }
  }
  function edit(value: string) {
    turn++
    revealed = visible && value ? '' : undefined
    preferences.tokenDraft = value || undefined
  }
</script>

<svelte:window onblur={hide} />
<div class="token">
  <div class="caption">
    <label for="tmdb-token">Token de lectura</label>
    {#if pending}
      <button disabled={preferences.saving} onclick={() => (preferences.tokenDraft = undefined)}>
        <Undo2 size={15} />Deshacer
      </button>
    {:else if saved}
      <button disabled={preferences.saving} onclick={() => (preferences.tokenDraft = null)}>
        <Trash2 size={15} />Eliminar
      </button>
    {/if}
  </div>
  <div
    class="finder"
    role="group"
    aria-label="Token de TMDB"
    onfocusout={(e) => {
      if (!e.currentTarget.contains(e.relatedTarget as Node | null)) hide()
    }}
  >
    <input
      id="tmdb-token"
      type={visible ? 'text' : 'password'}
      value={preferences.tokenDraft ?? revealed ?? ''}
      oninput={(e) => edit(e.currentTarget.value)}
      placeholder={saved && !pending ? '••••••••••••••••' : 'Pega tu API Read Access Token'}
      aria-describedby="tmdb-hint"
      disabled={preferences.saving}
      autocomplete="off"
      spellcheck={false}
      autocapitalize="off"
    />
    <button
      type="button"
      class="icon"
      aria-label={visible ? 'Ocultar token' : 'Mostrar token'}
      title={visible ? 'Ocultar token' : 'Mostrar token'}
      disabled={preferences.saving || removing}
      onclick={toggle}
    >
      {#if visible}<EyeOff />{:else}<Eye />{/if}
    </button>
  </div>
  <small id="tmdb-hint" role="status">
    {#if removing}
      Se eliminará de Windows al guardar.
    {:else if pending}
      Guarda los cambios para usar este token.
    {:else if saved}
      Pega otro token para reemplazarlo.
    {:else if preferences.tokenSource === 'environment'}
      El token que guardes aquí tendrá prioridad.
    {:else if preferences.tokenSource === 'unavailable'}
      Windows no pudo leer las credenciales de TMDB.
    {:else}
      Se guarda en las credenciales de Windows.
    {/if}
  </small>
</div>

<style>
  .token {
    margin: 0.35rem 0 1.4rem;
  }
  .caption {
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
  .caption label {
    margin: 0;
    min-height: 0;
    border: 0;
    font-weight: 600;
  }
  .caption button {
    font-size: 0.94rem;
    gap: 0.35rem;
    color: var(--secondary);
  }
  .caption button:hover {
    color: var(--accent);
  }
  .finder {
    padding-right: 0.2rem;
    margin: 0.55rem 0;
  }
  input::-ms-reveal {
    display: none;
  }
  input::placeholder {
    color: var(--muted);
    opacity: 1;
  }
  small {
    display: block;
  }
</style>
