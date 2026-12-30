<script lang="ts">
  import { t } from '../lib/i18n'
  import { cleanName, NAME } from '../lib/rooms'
  import Swatches from '../settings/Swatches.svelte'
  import { room } from '../state/room.svelte'
  import { colorNames } from './choices'
  import PhotoPicker from './PhotoPicker.svelte'
  import PhotoCrop from './PhotoCrop.svelte'
  let pending = $state.raw<File>()
  /** `name` is the one being typed next to it. Without it, this has its own field. */
  let { id, name }: { id: string; name?: string } = $props()
  function rename(e: Event & { currentTarget: HTMLInputElement }) {
    const written = cleanName(e.currentTarget.value)
    if (written) room.introduce({ ...room.card, name: written })
    e.currentTarget.value = room.card.name
  }
</script>

<!-- How the others see me. The button that opens it has its `id`. -->
<div {id} class="popup" popover="auto">
  {#if name === undefined}
    <label>
      {t('room.lobby.name')}
      <input
        value={room.card.name}
        maxlength={NAME}
        autocomplete="off"
        spellcheck="false"
        onchange={rename}
        onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
      />
    </label>
  {/if}
  <PhotoPicker
    who={{ ...room.card, name: name ?? room.card.name }}
    onchoose={(file) => (pending = file)}
    onremove={() => room.introduce({ ...room.card, picture: '' })}
  />
  <Swatches
    label={t('room.lobby.color')}
    options={colorNames()}
    bind:value={() => room.color, (color) => room.introduce({ ...room.card, color })}
  />
</div>
{#if pending}
  <PhotoCrop
    file={pending}
    onfinish={(picture) => {
      pending = undefined
      if (picture) room.introduce({ ...room.card, picture })
    }}
  />
{/if}

<style>
  .popup {
    inset: auto;
    width: min(23rem, calc(100vw - 2rem));
    margin: 0.7rem 0;
    padding: 1.3rem 1.4rem 1.5rem;
    color: var(--fg);
    position-area: bottom span-right;
    position-try-fallbacks: flip-inline;
  }
  label {
    display: grid;
    justify-content: stretch;
    gap: 0.5rem;
    min-height: 0;
    margin: 0 0 1.3rem;
    font-size: 1rem;
    font-weight: 600;
  }
  input {
    height: 2.7rem;
    padding: 0 0.9rem;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    background: var(--control);
    color: inherit;
    font-weight: 400;
    user-select: text;
  }
  input:focus-visible {
    outline: 0;
    border-color: var(--accent);
  }
  .popup :global(.field) {
    flex-direction: column;
    align-items: stretch;
    gap: 1rem;
    min-height: 0;
    margin: 1.3rem 0 0;
    padding-top: 1.2rem;
    border-top: 1px solid var(--line);
  }
  .popup :global(.colors) {
    display: grid;
    grid-template-columns: repeat(4, 2.75rem);
    justify-content: space-between;
    gap: 1rem;
    padding: 0 0.6rem;
  }
  .popup :global(.colors button) {
    width: 2.75rem;
    height: 2.75rem;
    padding: 0;
  }
</style>
