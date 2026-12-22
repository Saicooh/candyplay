<script lang="ts">
  import { ArrowLeft, Check, Info } from '@lucide/svelte'
  import { skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { onclose }: { onclose: () => void } = $props()
  let prefs = $derived(preferences.draft!)
  let candidate = $state(preferences.draft!.skin)
  function use() {
    prefs.skin = candidate
    prefs.skinAuto = false
    onclose()
  }
</script>

<button class="back" onclick={onclose}><ArrowLeft />Apariencia</button>
<div class="heading skins-title">
  <h1>Elige una skin</h1>
  <span>Frieren · T2 E7 · 08:14</span>
</div>
<div class="skins" role="radiogroup" aria-label="Skin del reproductor">
  {#each Object.entries(skins) as [id, name]}
    <label class={[{ chosen: candidate === id }]}>
      <PlayerPreview {prefs} skin={id} wide />
      <span><input type="radio" name="skin" value={id} bind:group={candidate} />{name}</span>
    </label>
  {/each}
</div>
<div class="settings-foot">
  <span><Info size={18} />Se mantienen el progreso, las pistas y los atajos.</span>
  <div class="actions">
    <button class="btn plain" onclick={onclose}>Cancelar</button>
    <button class="btn primary" onclick={use}><Check />Usar esta skin</button>
  </div>
</div>
