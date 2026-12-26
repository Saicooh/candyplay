<script lang="ts">
  import { ChevronDown, Gauge, RotateCcw } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { equipment } from '../commands/measure.svelte'
  import { stopListening } from '../commands/sound'
  import { decimal, t } from '../lib/i18n'
  import { advice, BUDGET, describe, even, room, scales, type Measured } from '../lib/picture'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import { notices } from '../state/notices.svelte'
  import { preferences } from '../state/preferences.svelte'
  let result = $state.raw<Measured>()
  let step = $state.raw<[done: number, total: number]>()
  let tested = $derived(step && ['', 'lines', 'sharp'][step[0]])
  let best = $derived(result && advice(result, equipment.generates))
  async function start() {
    if (!native) {
      dialogs.close()
      notices.show(t('dialogs.measure.desktop'))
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
    notices.show(t(preferences.dirty ? 'dialogs.measure.used' : 'dialogs.measure.same'))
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
    {!step[0]
      ? t('dialogs.measure.starting')
      : tested
        ? t('dialogs.measure.testing', { scale: scales[tested] })
        : t('dialogs.measure.testingResult')}
    {t('dialogs.measure.firstTime')}
  </p>
  <div class="bar wide"><i style:width={(100 * step[0]) / (step[1] || 1) + '%'}></i></div>
{:else if result && best}
  <p role="status">
    <!-- El modo y el escalado van en negrita, cada uno en su hueco del texto -->
    {#each t('dialogs.measure.advice').split(/\{(\w+)\}/) as part, i}
      {#if i % 2 === 0}{part}
      {:else if part === 'mode'}<b
          >{t(best.smooth ? 'dialogs.measure.smooth' : 'dialogs.measure.original')}</b
        >
      {:else}<b>{scales[best.scale]}</b>{/if}
    {/each}
  </p>
  <details class="fold">
    <summary>{t('dialogs.measure.results')}<ChevronDown /></summary>
    <p>{describe(result)}</p>
    <table>
      <thead>
        <tr>
          <th>{t('dialogs.measure.scale')}</th>
          <th>{t('dialogs.measure.time')}</th>
          <th>{t('dialogs.measure.result')}</th>
        </tr>
      </thead>
      <tbody>
        {#each result.costs as c (c.mode)}
          <tr>
            <td>{scales[c.mode]}</td>
            <td
              >{c.ms === null
                ? '—'
                : t('dialogs.measure.cost', { ms: decimal(c.ms, 1), budget: decimal(BUDGET, 1) })}</td
            >
            <td>{room(c)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p>
      {t(
        !result.hz
          ? 'dialogs.measure.unknownRate'
          : even(result.hz)
            ? 'dialogs.measure.evenRate'
            : 'dialogs.measure.unevenRate',
      )}
    </p>
  </details>
{:else}
  <p>{t('dialogs.measure.text')}</p>
{/if}
<div class="actions end">
  {#if result}
    <button class="btn plain" onclick={start}><RotateCcw />{t('dialogs.measure.again')}</button>
    <button class="btn plain" onclick={dialogs.close}>{t('dialogs.measure.keep')}</button>
    <button class="btn primary" onclick={use}>{t('dialogs.measure.use')}</button>
  {:else}
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" disabled={!!step} onclick={start}
      ><Gauge />{t('dialogs.measure.start')}</button
    >
  {/if}
</div>
