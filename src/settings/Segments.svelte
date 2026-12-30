<script lang="ts" generics="T extends string | number">
  let {
    label,
    options,
    value = $bindable(),
  }: { label: string; options: [value: T, name: string][]; value: T } = $props()
</script>

<div
  class="segments"
  role="group"
  aria-label={label}
  style:grid-template-columns="repeat({options.length}, minmax(0, auto))"
>
  {#each options as [v, name] (v)}
    <button type="button" aria-pressed={value === v} onclick={() => (value = v)}>{name}</button>
  {/each}
</div>

<style>
  .segments {
    display: grid;
    gap: 0.4rem;
    font-variant-numeric: tabular-nums;
  }
  button {
    min-height: 2.35rem;
    padding: 0.2rem 0.4rem;
    background: var(--control);
    font-size: 0.92rem;
  }
  button:hover {
    background: var(--hover);
  }
  button[aria-pressed='true'] {
    background: var(--active);
    color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
</style>
