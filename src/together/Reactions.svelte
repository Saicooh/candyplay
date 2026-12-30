<script lang="ts">
  import { RotateCcw, SmilePlus } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { place, reactions, usual, type Reaction } from '../lib/reactions'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  let { quiet = false }: { quiet?: boolean } = $props()
  const drawings = import.meta.glob<string>('../assets/emoji/*.svg', {
    eager: true,
    query: '?url',
    import: 'default',
  })
  const drawing = (kind: Reaction) => drawings[`../assets/emoji/${kind}.svg`]
  let chosen = $derived(preferences.saved.reactions)
  let at = $state(0)
  const keep = (reactions: Reaction[]) => room.remember({ reactions })
</script>

{#snippet emoji(kind: Reaction)}<img src={drawing(kind)} alt="" draggable="false" />{/snippet}

<button type="button" class={quiet ? 'quiet' : 'btn'} popovertarget="room-reactions">
  <SmilePlus size={quiet ? 16 : 18} /><span>{t('room.reactions.title')}</span>
</button>
<div id="room-reactions" class={['popup', { end: !quiet }]} popover="auto">
  <div class="top">
    <h3>{t('room.reactions.title')}</h3>
    {#if chosen.join() !== usual.join()}
      <button
        type="button"
        class="icon"
        aria-label={t('room.reactions.reset')}
        title={t('room.reactions.reset')}
        onclick={() => keep([...usual])}><RotateCcw size={17} /></button
      >
    {/if}
  </div>
  <p>{t('room.reactions.how')}</p>
  <div class="places" role="group" aria-label={t('room.reactions.keys')}>
    {#each chosen as kind, i (i)}
      <button
        type="button"
        class={{ on: i === at }}
        aria-pressed={i === at}
        aria-label={`${i + 1}, ${t(`player.room.react.${kind}`)}`}
        onclick={() => (at = i)}>{@render emoji(kind)}<kbd>{i + 1}</kbd></button
      >
    {/each}
  </div>
  <div class="all" role="group" aria-label={t('room.reactions.all')}>
    {#each reactions as kind (kind)}
      <button
        type="button"
        class={{ used: chosen.includes(kind) }}
        aria-pressed={chosen[at] === kind}
        aria-label={t(`player.room.react.${kind}`)}
        title={t(`player.room.react.${kind}`)}
        onclick={() => keep(place(chosen, at, kind))}>{@render emoji(kind)}</button
      >
    {/each}
  </div>
</div>

<style>
  .quiet {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 1.8rem;
    color: inherit;
    font-size: 0.9rem;
    opacity: 0.75;
  }
  .quiet:hover {
    opacity: 1;
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }
  .popup {
    inset: auto;
    width: min(23rem, calc(100vw - 2rem));
    max-height: calc(100vh - 1rem);
    margin: 0.5rem 0;
    padding: 1.1rem 1.2rem 1.2rem;
    overflow: auto;
    color: var(--fg);
    position-area: bottom span-right;
    position-try-fallbacks: flip-block;
  }
  .popup.end {
    position-area: bottom span-left;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 2rem;
  }
  h3 {
    margin: 0;
    font-size: 1rem;
  }
  p {
    margin: 0 0 0.9rem;
    color: var(--secondary);
    font-size: 0.9rem;
    line-height: 1.4;
  }
  .places,
  .all {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 0.35rem;
  }
  .places {
    margin-bottom: 0.9rem;
    padding-bottom: 0.9rem;
    border-bottom: 1px solid var(--line);
  }
  .popup .places button,
  .popup .all button {
    display: grid;
    place-items: center;
    gap: 0.25rem;
    width: 100%;
    height: auto;
    padding: 0.5rem 0;
    border-radius: 0.6rem;
  }
  .popup .places button {
    background: var(--control);
  }
  .places .on {
    outline: 2px solid var(--accent);
    outline-offset: -1px;
  }
  .popup .all button:hover,
  .popup .places button:hover {
    background: var(--hover);
  }
  .all .used {
    opacity: 0.35;
  }
  img {
    width: 1.8rem;
    height: 1.8rem;
  }
  kbd {
    padding: 0;
    border: 0;
    background: none;
    color: var(--secondary);
    font: inherit;
    font-size: 0.8rem;
    line-height: 1;
  }
  .popup .icon {
    width: 2rem;
    height: 2rem;
    padding: 0;
  }
</style>
