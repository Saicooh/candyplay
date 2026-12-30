<script lang="ts">
  import { Check } from '@lucide/svelte'
  let {
    label,
    options,
    disabled = false,
    value = $bindable(),
  }: { label: string; options: Record<string, string>; disabled?: boolean; value: string } = $props()
  const dark = (color: string) => parseInt(color.slice(1, 3), 16) < 128
</script>

<div class="field" role="group" aria-label={label}>
  <span>{label}<small>{options[value]}</small></span>
  <div class="colors">
    {#each Object.entries(options) as [color, name] (color)}
      <button
        type="button"
        class={{ chosen: color === value }}
        style:background={color}
        style:color={dark(color) ? 'white' : undefined}
        title={name}
        aria-label={name}
        aria-pressed={color === value}
        {disabled}
        onclick={() => (value = color)}
      >
        {#if color === value}<Check size={16} />{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  small {
    margin-left: 0.7rem;
  }
  button {
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg) 28%, transparent);
  }
</style>
