<script lang="ts">
  import {
    ArrowLeft,
    Camera,
    ChevronDown,
    ChevronUp,
    Equal,
    Gauge,
    ListVideo,
    Lock,
    Maximize,
    Moon,
    PictureInPicture2,
    Plus,
    SkipForward,
    X,
  } from '@lucide/svelte'
  import { controlNames, skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { onclose }: { onclose: () => void } = $props()
  const icons: Record<string, typeof Moon> = {
    next: SkipForward,
    smooth: Moon,
    speed: Gauge,
    full: Maximize,
    shot: Camera,
    list: ListVideo,
    float: PictureInPicture2,
  }
  let dragged = -1
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
  function move(from: number, to: number) {
    if (from < 0 || to < 0 || to >= prefs.controls.length) return
    const [v] = prefs.controls.splice(from, 1)
    prefs.controls.splice(to, 0, v)
  }
</script>

<button class="back" onclick={onclose}><ArrowLeft />Apariencia</button>
<div class="settings-layout">
  <section>
    <h2>Personalizar controles</h2>
    <div class="field group">
      <h3>Visibles</h3>
      {prefs.controls.length} de {Object.keys(controlNames).length}
    </div>
    {#each prefs.controls as key, i (key)}
      {const Icon = $derived(icons[key])}
      <div
        class="field control"
        role="group"
        aria-label={controlNames[key]}
        draggable="true"
        ondragstart={() => (dragged = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={(e) => {
          e.preventDefault()
          move(dragged, i)
          dragged = -1
        }}
      >
        <span><Equal /><Icon />{controlNames[key]}</span>
        <div>
          <button
            class="icon"
            disabled={i === 0}
            aria-label={'Subir ' + controlNames[key]}
            onclick={() => move(i, i - 1)}
          >
            <ChevronUp />
          </button><button
            class="icon"
            disabled={i === prefs.controls.length - 1}
            aria-label={'Bajar ' + controlNames[key]}
            onclick={() => move(i, i + 1)}
          >
            <ChevronDown />
          </button><button
            class="icon"
            aria-label={'Ocultar ' + controlNames[key]}
            onclick={() => prefs.controls.splice(i, 1)}
          >
            <X />
          </button>
        </div>
      </div>
    {:else}<p>Solo se mostrarán los controles básicos.</p>{/each}
    <hr />
    <h3>Disponibles</h3>
    {#each Object.keys(controlNames).filter((k) => !prefs.controls.includes(k)) as key}
      {const Icon = $derived(icons[key])}
      <div class="field control">
        <span><Icon />{controlNames[key]}</span><button
          class="btn"
          onclick={() => prefs.controls.push(key)}
        >
          <Plus />Añadir
        </button>
      </div>
    {:else}<p>Todos los botones están visibles.</p>{/each}
  </section>
  <section>
    <div class="field group">
      <h2>Vista previa</h2>
      {skins[skin]}
    </div>
    <PlayerPreview {prefs} {skin} subtitles={false} />
    <div class="hint">
      <Lock />
      <p>
        <b>El tiempo, la pausa, los saltos y las pistas se mantienen en su sitio.</b><br />Arrastra los
        demás botones o usa las flechas para cambiar el orden.
      </p>
    </div>
  </section>
</div>
