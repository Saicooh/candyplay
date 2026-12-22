<script lang="ts">
  import { Upload } from '@lucide/svelte'
  import { restore } from '../commands/history'
  import { clock, dayName, plural } from '../lib/format'
  import { dialogs } from '../state/dialogs.svelte'
  const copy = dialogs.copy!
  let keep = $state<'furthest' | 'mine' | 'copy'>('furthest')
  const options = [
    { value: 'furthest', name: 'El que llegue más lejos' },
    { value: 'mine', name: 'El de esta biblioteca' },
    { value: 'copy', name: 'El de la copia' },
  ] as const
  const at = ([position, watched]: [number, boolean]) =>
    watched ? 'Visto' : position ? clock(position) : 'Sin empezar'
  const episodes = (n: number) => plural(n, 'episodio')
</script>

<p>Copia del {dayName(copy.created).toLowerCase()} con {episodes(copy.total)}.</p>
<ul class="facts">
  <li><b>{copy.fresh}</b> {copy.fresh === 1 ? 'recuperará' : 'recuperarán'} su progreso</li>
  {#if copy.conflicts}<li>
      <b>{copy.conflicts}</b>
      {copy.conflicts === 1 ? 'tiene' : 'tienen'} un progreso distinto en esta biblioteca
    </li>{/if}
  {#if copy.absent}<li>
      <b>{copy.absent}</b>
      {copy.absent === 1 ? 'no está' : 'no están'} en esta biblioteca y no se {copy.absent === 1
        ? 'añadirá'
        : 'añadirán'}
    </li>{/if}
</ul>
{#if copy.conflicts}
  <table>
    <thead><tr><th>Episodio</th><th>Aquí</th><th>En la copia</th></tr></thead>
    <tbody>
      {#each copy.examples as e}
        <tr>
          <td>{e.title} · {e.season ? `T${e.season} E${e.episode}` : `Especial ${e.episode}`}</td>
          <td>{at(e.mine)}</td>
          <td>{at(e.copy)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <fieldset class="choices">
    <legend>Cuando sean distintos, conservar</legend>
    {#each options as o}
      <label><input type="radio" name="keep" value={o.value} bind:group={keep} />{o.name}</label>
    {/each}
  </fieldset>
{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>Cancelar</button>
  <button class="btn primary" onclick={() => restore(copy.path, keep)}><Upload />Restaurar</button>
</div>
