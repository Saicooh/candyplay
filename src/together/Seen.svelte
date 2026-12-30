<script lang="ts">
  import { t } from '../lib/i18n'
  import type { Card } from '../lib/rooms'
  import Face from './Face.svelte'
  let { who }: { who: Card } = $props()
  let name = $derived(who.name.trim() || t('room.lobby.name'))
</script>

<!-- What the others see over the video and in the chat. -->
<div class="seen" aria-hidden="true">
  <div class="person">
    <Face {who} size={3} />
    <span><b>{name}</b><small><i></i>{t('room.states.watching')}</small></span>
  </div>
  <div class="message" style:--tone={who.color}>
    <Face {who} size={1.9} />
    <p><b>{name}</b>{t('room.lobby.hello')}</p>
  </div>
</div>

<style>
  .seen {
    display: grid;
    gap: 0.6rem;
    width: 18rem;
    max-width: 100%;
    color: white;
  }
  .person,
  .message {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    min-width: 0;
    background: #121118d9;
    box-shadow: 0 0.6rem 1.8rem #0004;
  }
  .person {
    justify-self: start;
    max-width: 100%;
    padding: 0.5rem 1.4rem 0.5rem 0.5rem;
    border-radius: 3rem;
  }
  .message {
    align-items: start;
    gap: 0.65rem;
    padding: 0.7rem 1rem 0.75rem 0.7rem;
    border-radius: 0.3rem 1.1rem 1.1rem 1.1rem;
  }
  span,
  p {
    min-width: 0;
  }
  b {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1.3;
  }
  p {
    color: #ececf1;
    font-size: 0.96rem;
  }
  p b {
    color: color-mix(in oklab, var(--tone) 72%, white);
    font-size: 0.88rem;
  }
  small {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    color: #c9c8d2;
    font-size: 0.85rem;
  }
  i {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: #78e1ba;
  }
</style>
