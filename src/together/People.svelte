<script lang="ts">
  import { Crown, UserMinus } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { stateOf } from '../lib/rooms'
  import { dialogs } from '../state/dialogs.svelte'
  import { room } from '../state/room.svelte'
  import Face from './Face.svelte'
  let view = $derived(room.view!)
  let people = $derived(view.people.map((person) => ({ person, state: stateOf(person, view) })))
</script>

<ul aria-label={t('room.people', { n: view.people.length })}>
  {#each people as { person, state, person: { id, name } } (id)}
    <li class={state}>
      <span class="portrait">
        <Face who={person} size={2.9} faint={state === 'gone'} />
        {#if id === view.host}<i title={t('room.host')}><Crown /></i>{/if}
      </span>
      <span class="grow">
        <b title={name}>{id === view.me ? t('room.you', { name }) : name}</b>
        <small>{t(`room.states.${state}`)}</small>
        {#if id === view.host}<span class="spoken">{t('room.host')}</span>{/if}
      </span>
      {#if room.hosting && id !== view.me && view.status === 'in'}
        {#if person.here}
          <button
            class="icon"
            title={t('room.give', { name })}
            aria-label={t('room.give', { name })}
            onclick={() => dialogs.show('roomHost', { person })}><Crown size={18} /></button
          >
        {/if}
        <button
          class="icon"
          title={t('room.kick', { name })}
          aria-label={t('room.kick', { name })}
          onclick={() => dialogs.show('roomKick', { person })}><UserMinus size={18} /></button
        >
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(19rem, 1fr));
    gap: 0.6rem;
    margin: 1.2rem 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    min-width: 0;
    min-height: 4.1rem;
    padding: 0.55rem 0.5rem 0.55rem 0.7rem;
    border-radius: 0.9rem;
    background: color-mix(in srgb, var(--control) 62%, transparent);
  }
  .portrait {
    position: relative;
  }
  i {
    position: absolute;
    right: -0.35rem;
    bottom: -0.25rem;
    display: grid;
    place-items: center;
    width: 1.35rem;
    height: 1.35rem;
    border-radius: 50%;
    background: var(--panel);
    color: var(--alert);
  }
  i :global(svg) {
    width: 0.85rem;
    height: 0.85rem;
    stroke-width: 2.3;
  }
  b {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  small {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    font-size: 0.88rem;
  }
  small::before {
    content: '';
    flex: none;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--muted);
  }
  :is(.watching, .prepared, .different) small::before {
    background: var(--info);
  }
  :is(.missing, .loading) small::before {
    background: var(--alert);
  }
  .icon {
    width: 2.15rem;
    height: 2.15rem;
  }
  .icon + .icon {
    margin-left: -0.7rem;
  }
  .spoken {
    position: absolute;
    clip-path: inset(50%);
  }
  @media (prefers-reduced-motion: no-preference) {
    .loading small::before {
      animation: breathe 0.7s ease-in-out infinite alternate;
    }
  }
</style>
