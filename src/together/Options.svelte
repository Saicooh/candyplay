<script lang="ts">
  import { DoorClosed, SlidersHorizontal } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import type { Control, Door } from '../lib/rooms'
  import Segments from '../settings/Segments.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import { controls, doors } from './choices'

  let view = $derived(room.view!)
  let box: HTMLDivElement
  // Waiting for everybody only makes sense before the episode starts.
  let waits = $derived(view.check || (view.phase === 'paused' && room.unstarted))

  function letIn(door: Door) {
    if (door !== 'closed') preferences.saved.roomDoor = door
    void room.send({ type: 'room', door })
  }
  function lead(control: Control) {
    preferences.saved.roomControl = control
    void room.send({ type: 'room', control })
  }
</script>

<button class="btn" popovertarget="room-options"
  ><SlidersHorizontal size={18} />{t('room.options')}</button
>
<div id="room-options" class="popup" popover="auto" bind:this={box}>
  <h3>{t('room.door.title')}</h3>
  <Segments label={t('room.door.title')} options={doors()} bind:value={() => view.door, letIn} />
  <h3>{t('room.control.title')}</h3>
  <Segments label={t('room.control.title')} options={controls()} bind:value={() => view.control, lead} />
  {#if waits}
    <label>
      {t('room.check')}
      <input
        type="checkbox"
        role="switch"
        bind:checked={() => view.check, (on) => void room.send({ type: 'check', on })}
      />
    </label>
  {/if}
  {#if preferences.saved.discord}
    <label>
      <span
        >{t('room.discord.title')}{#if preferences.saved.discordInvite}<small
            >{t('room.discord.how')}</small
          >{/if}</span
      >
      <input
        type="checkbox"
        role="switch"
        bind:checked={
          () => preferences.saved.discordInvite,
          (on) => {
            preferences.saved.discordInvite = on
            if (preferences.draft) preferences.draft.discordInvite = on
          }
        }
      />
    </label>
  {:else}
    <div class="line">
      {t('room.discord.title')}
      <button onclick={() => router.go('settings', 'integrations')}>{t('room.discord.turnOn')}</button>
    </div>
  {/if}
  <button
    class="end"
    onclick={() => {
      box.hidePopover()
      void dialogs.show('roomEnd')
    }}><DoorClosed size={18} />{t('room.end')}</button
  >
</div>

<style>
  .popup {
    inset: auto;
    width: min(25.5rem, 92vw);
    margin: 0.5rem 0 0;
    padding: 1.1rem 1.2rem 0.6rem;
    color: var(--fg);
    position-area: bottom span-left;
  }
  h3 {
    margin: 0 0 0.55rem;
    font-size: 0.98rem;
  }
  .popup :global(.segments) {
    margin-bottom: 1.1rem;
    justify-content: start;
  }
  .popup :global(.segments button) {
    height: auto;
    min-height: 2.2rem;
    padding: 0 0.8rem;
    white-space: nowrap;
  }
  label,
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    min-height: 2.9rem;
    margin: 0;
    padding-block: 0.5rem;
    border-top: 1px solid var(--line);
    font-size: 0.98rem;
    font-weight: 600;
  }
  small {
    font-size: 0.87rem;
  }
  .line button {
    height: auto;
    padding: 0;
    color: var(--accent);
    font-weight: 600;
  }
  .line button:hover {
    text-decoration: underline;
  }
  .end {
    width: 100%;
    justify-content: start;
    gap: 0.7rem;
    height: 3rem;
    padding: 0;
    border-top: 1px solid var(--line);
    border-radius: 0;
    font-weight: 600;
  }
</style>
