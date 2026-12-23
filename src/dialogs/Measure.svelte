<script lang="ts">
  import { Gauge, RotateCcw } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { equipment } from '../commands/measure.svelte'
  import { stopListening } from '../commands/sound'
  import { advice, BUDGET, describe, even, room, scales, type Measured } from '../lib/picture'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  let result = $state.raw<Measured>()
  let step = $state.raw<[done: number, total: number]>()
  let best = $derived(result && advice(result))
  const comma = (n: number) => n.toFixed(1).replace('.', ',')
  async function start() {
    if (!native) {
      dialogs.close()
      notices.show('La prueba necesita la aplicación de escritorio.')
      return
    }
    result = undefined
    step = [0, 0]
    result = await equipment.measure((...now) => (step = now))
    step = undefined
    await tick()
    dialogs.element.querySelector<HTMLElement>('.actions .primary')?.focus()
  }
  function use() {
    Object.assign(preferences.draft ?? {}, best)
    dialogs.close()
    notices.show(
      preferences.dirty
        ? 'Recomendación aplicada. Guarda los cambios para conservarla.'
        : 'Ya tenías lo recomendado.',
    )
  }
  $effect(() => {
    // Cerrar el diálogo cancela la prueba y no cambia nada.
    const stop = () => step && stopListening()
    dialogs.element.addEventListener('close', stop)
    return () => dialogs.element.removeEventListener('close', stop)
  })
</script>

{#if step}
  <p role="status">
    {step[0]
      ? `Probando ${scales[['off', 'lines', 'sharp'][step[0]]] ?? 'el resultado'}…`
      : 'Empezando…'}
    La primera vez tarda cerca de medio minuto.
  </p>
  <div class="bar wide"><i style:width={(100 * step[0]) / (step[1] || 1) + '%'}></i></div>
{:else if result && best}
  <p class="crumbs">{describe(result)}</p>
  <table>
    <thead><tr><th>Escalado</th><th>Tiempo por imagen</th><th>Resultado</th></tr></thead>
    <tbody>
      {#each result.costs as c (c.mode)}
        <tr>
          <td>{scales[c.mode]}</td>
          <td>{c.ms === null ? '—' : `${comma(c.ms)} de ${comma(BUDGET)} ms`}</td>
          <td>{room(c)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p>
    <b>Recomendado: {best.smooth ? 'Fluido' : 'Original'} y escalado {scales[best.scale]}.</b>
    {#if !result.hz}Windows no indica la frecuencia de la pantalla.
    {:else if even(result.hz)}En esta pantalla cada imagen dura lo mismo, así que Original ya va parejo.
    {:else}En esta pantalla unas imágenes duran más que otras, y Fluido reparte la diferencia.{/if}
  </p>
  <p>Si cambias de pantalla, de resolución o de tarjeta gráfica, conviene repetir la prueba.</p>
{:else}
  <p>
    Mide cuánto tarda tu tarjeta gráfica con cada tipo de escalado y mira la frecuencia de la pantalla.
    Con eso recomienda los ajustes de imagen que no pierden fotogramas.
  </p>
  <p>Usa un vídeo de prueba que no se ve. Puedes cancelar cuando quieras y todo seguirá como estaba.</p>
{/if}
<div class="actions end">
  {#if result}
    <button class="btn plain" onclick={start}><RotateCcw />Repetir</button>
    <button class="btn plain" onclick={dialogs.close}>Dejar como está</button>
    <button class="btn primary" onclick={use}>Usar lo recomendado</button>
  {:else}
    <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
    <button class="btn primary" disabled={!!step} onclick={start}><Gauge />Empezar</button>
  {/if}
</div>
