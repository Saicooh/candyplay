<script lang="ts">
  import { Minus, Plus } from '@lucide/svelte'
  import { decimal, t } from '../lib/i18n'
  import Segments from './Segments.svelte'
  import { playbackSpeed, speedAtPosition, speedMax, speedMin, speedPosition } from '../lib/settings'

  let { value = $bindable() }: { value: number } = $props()
  const label = t('settings.playback.speed')
  const presets = [0.75, 1, 1.25, 1.5, 1.75, 2]
  const position = (speed: number) => speedPosition(speed) + '%'
  const rate = (n: number) => decimal(n) + '×'

  function adjust(event: KeyboardEvent) {
    const up = event.key === 'ArrowRight' || event.key === 'ArrowUp'
    if (!up && event.key !== 'ArrowLeft' && event.key !== 'ArrowDown') return
    event.preventDefault()
    value = playbackSpeed(value + (up ? 0.01 : -0.01))
  }
</script>

<div class="speed" role="group" aria-label={label}>
  <div class="speed-label">
    <span>{label}</span>
    <div class="stepper">
      <button
        aria-label={t('player.panel.less', { name: label })}
        disabled={value <= speedMin}
        onclick={() => (value = playbackSpeed(value - 0.05))}><Minus size={16} /></button
      >
      <output>{rate(value)}</output>
      <button
        aria-label={t('player.panel.more', { name: label })}
        disabled={value >= speedMax}
        onclick={() => (value = playbackSpeed(value + 0.05))}><Plus size={16} /></button
      >
    </div>
  </div>
  <div class="track" style:--fill={position(value)}>
    <input
      type="range"
      aria-label={label}
      aria-valuemin={speedMin}
      aria-valuemax={speedMax}
      aria-valuenow={value}
      aria-valuetext={rate(value)}
      min="0"
      max="100"
      step="0.5"
      onkeydown={adjust}
      bind:value={() => speedPosition(value), (percent) => (value = speedAtPosition(percent))}
    />
    <div class="marks" aria-hidden="true">
      {#each [speedMin, 0.75, 1, 1.5, speedMax] as n}
        <span style:left={position(n)}>{rate(n)}</span>
      {/each}
    </div>
  </div>
  <Segments {label} options={presets.map((n) => [n, rate(n)])} bind:value />
</div>

<style>
  .speed {
    padding: 1rem 0 1.3rem;
    border-bottom: 1px solid var(--line);
    font-variant-numeric: tabular-nums;
  }
  .speed-label,
  .stepper {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 1.04rem;
    font-weight: 600;
  }
  .stepper {
    padding: 0.2rem;
    background: var(--control);
    border-radius: 0.72rem;
  }
  .stepper button {
    width: 2rem;
    height: 2rem;
  }
  output {
    min-width: 4.4rem;
    text-align: center;
    color: var(--accent);
    font-size: 1.17rem;
  }
  .track {
    --thumb: 1.16rem;
    margin: 0.55rem 0 1rem;
  }
  input {
    display: block;
    width: 100%;
    margin: 0;
    height: 2rem;
    background: transparent;
    border-radius: 0.4rem;
  }
  @supports selector(input::-webkit-slider-thumb) {
    input {
      appearance: none;
    }
  }
  input::-webkit-slider-runnable-track {
    height: 0.4rem;
    background: linear-gradient(to right, var(--accent) var(--fill), var(--line) var(--fill));
    border-radius: 1rem;
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: var(--thumb);
    height: var(--thumb);
    margin-top: calc((0.4rem - var(--thumb)) / 2);
    background: var(--accent);
    border: 2px solid var(--bg);
    border-radius: 50%;
    box-shadow: 0 0 0 1px var(--accent);
    cursor: grab;
  }
  input:is(:hover, :focus-visible, :active)::-webkit-slider-thumb {
    box-shadow:
      0 0 0 1px var(--accent),
      0 0 0 0.42rem var(--active);
  }
  input:active::-webkit-slider-thumb {
    cursor: grabbing;
  }
  .marks {
    position: relative;
    height: 1.3rem;
    margin-inline: calc(var(--thumb) / 2);
    color: var(--muted);
    font-size: 0.85rem;
  }
  .marks span {
    position: absolute;
    transform: translateX(-50%);
  }
  .marks span:first-child {
    transform: translateX(-0.55rem);
  }
  .marks span:last-child {
    transform: translateX(calc(-100% + 0.55rem));
  }
  button:enabled:hover {
    background: var(--hover);
  }
</style>
