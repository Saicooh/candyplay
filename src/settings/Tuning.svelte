<script lang="ts">
  import { ChevronDown, RotateCcw } from '@lucide/svelte'
  import { recommended, tuning, type Option } from '../lib/tuning'
  import { preferences } from '../state/preferences.svelte'
  let { engine, name }: { engine: string; name: string } = $props()
  let options = $derived(tuning[engine] ?? [])
  let main = $derived(options.filter((o) => !o.extra))
  let extra = $derived(options.filter((o) => o.extra))
  let values = $derived(preferences.draft!.tune[engine])
  let changed = $derived(options.some((o) => values[o.id] !== o.value))
</script>

{#snippet control(o: Option)}
  <label class="described">
    <span>
      {o.name}
      {#if o.note}<small>{o.note}</small>{/if}
    </span>
    {#if 'choices' in o}
      <select bind:value={values[o.id]}>
        {#each o.choices as [value, text] (value)}<option {value}>{text}</option>{/each}
      </select>
    {:else if 'min' in o}
      <span class="range">
        <input type="range" bind:value={values[o.id]} min={o.min} max={o.max} step={o.step} />
        {values[o.id]}{o.unit}
      </span>
    {:else}
      <input
        type="checkbox"
        role="switch"
        bind:checked={() => !!values[o.id], (on) => (values[o.id] = on)}
      />
    {/if}
  </label>
{/snippet}

{#if options.length}
  <div class="tuning" role="group" aria-label={'Opciones de ' + name}>
    {#each main as o (engine + o.id)}{@render control(o)}{/each}
    {#if extra.length}
      <details>
        <summary>Más opciones de {name}<ChevronDown /></summary>
        {#each extra as o (engine + o.id)}{@render control(o)}{/each}
      </details>
    {/if}
    {#if changed}
      <button class="btn plain" onclick={() => (preferences.draft!.tune[engine] = recommended(engine))}>
        <RotateCcw />Valores recomendados
      </button>
    {/if}
  </div>
{/if}
