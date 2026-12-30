<script lang="ts">
  import { Server } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { serverName } from '../lib/rooms'
  import { preferences } from '../state/preferences.svelte'
  import { room } from '../state/room.svelte'
  let { needed = false }: { needed?: boolean } = $props()
  let text = $state(preferences.saved.roomServer)
  let wrong = $derived(!!text.trim() && !serverName(text))
  let own = $derived(preferences.saved.roomServer)
  function write() {
    // Half an address must not replace the one that works.
    const name = serverName(text)
    if (name || !text.trim()) room.remember({ roomServer: name ?? '' })
  }
</script>

<!-- Which server the rooms use. Most people never need it. -->
<button type="button" class={needed ? 'btn' : 'quiet'} popovertarget="room-server">
  <Server size={needed ? 20 : 16} /><span>{own || t('room.server.title')}</span>
</button>
<div id="room-server" class="popup" popover="auto">
  <label for="room-address">{t('room.server.title')}</label>
  <input
    id="room-address"
    autocomplete="off"
    spellcheck="false"
    autocapitalize="off"
    placeholder={room.usual ? t('room.server.usual') : 'rooms.example.org'}
    aria-invalid={wrong}
    aria-describedby="room-address-note"
    bind:value={text}
    oninput={write}
    onkeydown={(e) => {
      if (e.key !== 'Enter' || wrong) return
      e.preventDefault()
      e.currentTarget.closest<HTMLElement>('[popover]')?.hidePopover()
    }}
  />
  <small id="room-address-note" class={{ wrong }} role="status"
    >{t(wrong ? 'room.server.wrong' : room.usual ? 'room.server.note' : 'room.server.needed')}</small
  >
</div>

<style>
  .quiet {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    max-width: 100%;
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
  .quiet span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .popup {
    inset: auto;
    width: min(23rem, calc(100vw - 2rem));
    margin: 0.5rem 0;
    padding: 1.2rem 1.4rem 1.3rem;
    color: var(--fg);
    position-area: bottom span-right;
    position-try-fallbacks: flip-block;
  }
  label {
    min-height: 0;
    margin: 0 0 0.6rem;
    font-size: 1rem;
    font-weight: 600;
  }
  input {
    width: 100%;
    height: 2.7rem;
    padding: 0 0.9rem;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    background: var(--control);
    color: inherit;
    user-select: text;
  }
  input:focus-visible {
    outline: 0;
    border-color: var(--accent);
  }
  input[aria-invalid='true'] {
    border-color: var(--alert);
  }
  small {
    display: block;
    margin-top: 0.6rem;
    line-height: 1.4;
  }
  .wrong {
    color: var(--alert);
  }
</style>
