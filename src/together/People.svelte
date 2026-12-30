<script lang="ts">
  import { Check, Copy, Crown, UserMinus, UserRoundPlus } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { stateOf, type Person } from '../lib/rooms'
  import { dialogs } from '../state/dialogs.svelte'
  import { notices } from '../state/notices.svelte'
  import { room } from '../state/room.svelte'
  import Face from './Face.svelte'
  import Look from './Look.svelte'

  const SEATS = 16
  let view = $derived(room.view!)
  let people = $derived(view.people.map((person) => ({ person, state: stateOf(person, view) })))
  let open = $derived(!!view.code && view.door !== 'closed' && view.people.length < SEATS)
  let copied = $state(false)
  let timer: ReturnType<typeof setTimeout>
  async function copy() {
    try {
      await navigator.clipboard.writeText(view.code)
      copied = true
      clearTimeout(timer)
      timer = setTimeout(() => (copied = false), 2200)
    } catch (e) {
      notices.fail(e)
    }
  }
  function ask(e: MouseEvent, name: 'roomHost' | 'roomKick', person: Person) {
    ;(e.currentTarget as HTMLElement).closest<HTMLElement>('[popover]')?.hidePopover()
    void dialogs.show(name, { person })
  }
</script>

{#snippet card(person: Person, state: string)}
  <span class="portrait">
    <Face who={person} size={2.6} faint={state === 'gone'} />
    {#if person.id === view.host}<i title={t('room.host')}><Crown /></i>{/if}
  </span>
  <span class="grow">
    <b title={person.name}
      >{person.id === view.me ? t('room.you', { name: person.name }) : person.name}</b
    >
    {#if state !== 'here'}<small class={state}>{t(`room.states.${state as 'watching'}`)}</small>{/if}
    {#if person.id === view.host}<span class="spoken">{t('room.host')}</span>{/if}
  </span>
{/snippet}

<ul aria-label={t('room.people', { n: view.people.length })}>
  {#each people as { person, state } (person.id)}
    <li>
      {#if room.hosting && person.id !== view.me && view.status === 'in'}
        <button
          class="person"
          popovertarget={'person-' + person.id}
          aria-label={t('room.manage', { name: person.name })}>{@render card(person, state)}</button
        >
        <div id={'person-' + person.id} class="popup menu" popover="auto">
          {#if person.here}
            <button onclick={(e) => ask(e, 'roomHost', person)}
              ><Crown size={18} />{t('room.give', { name: person.name })}</button
            >
          {/if}
          <button onclick={(e) => ask(e, 'roomKick', person)}
            ><UserMinus size={18} />{t('room.kick', { name: person.name })}</button
          >
        </div>
      {:else if person.id === view.me && view.status === 'in'}
        <button class="person" popovertarget="room-me" title={t('room.photo.edit')}
          >{@render card(person, state)}</button
        >
        <Look id="room-me" />
      {:else}<div class="person">{@render card(person, state)}</div>{/if}
    </li>
  {/each}
  {#if open}
    <li>
      <button class={['person invite', { alone: people.length < 2 }]} onclick={copy} title={view.code}>
        <span class="seat"><UserRoundPlus /></span>
        <span class="grow" aria-live="polite">
          <b>{t(copied ? 'room.invite.copied' : 'room.invite.code')}</b>
          <code>{view.code}</code>
        </span>
        {#if copied}<Check size={18} />{:else}<Copy size={18} />{/if}
      </button>
    </li>
  {/if}
</ul>

<style>
  ul {
    display: flex;
    flex-wrap: wrap;
    flex: none;
    gap: 0.6rem;
    margin: 0 0 1.3rem;
    padding: 0;
    list-style: none;
  }
  li {
    min-width: 0;
    max-width: 100%;
  }
  .person {
    display: flex;
    align-items: center;
    justify-content: start;
    gap: 0.75rem;
    width: 100%;
    max-width: 17rem;
    min-height: 3.7rem;
    padding: 0.5rem 1.1rem 0.5rem 0.6rem;
    border-radius: 2rem;
    background: color-mix(in srgb, var(--control) 62%, transparent);
    letter-spacing: 0;
  }
  button.person:hover {
    background: var(--hover);
    color: inherit;
  }
  .portrait {
    position: relative;
  }
  i {
    position: absolute;
    right: -0.3rem;
    bottom: -0.25rem;
    display: grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    border-radius: 50%;
    background: var(--panel);
    color: var(--alert);
  }
  i :global(svg) {
    width: 0.8rem;
    height: 0.8rem;
    stroke-width: 2.3;
  }
  .grow {
    line-height: 1.3;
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
    gap: 0.4rem;
    font-size: 0.86rem;
    white-space: nowrap;
  }
  small::before {
    content: '';
    flex: none;
    width: 0.48rem;
    height: 0.48rem;
    border-radius: 50%;
    background: var(--muted);
  }
  :is(.watching, .prepared, .different)::before {
    background: var(--info);
  }
  :is(.missing, .loading)::before {
    background: var(--alert);
  }
  .invite {
    max-width: 24rem;
    border: 1px dashed color-mix(in srgb, var(--fg) 24%, transparent);
    background: none;
  }
  .invite.alone {
    border: 1px solid color-mix(in srgb, var(--accent) 55%, transparent);
    background: var(--active);
  }
  .seat {
    display: grid;
    place-items: center;
    flex: none;
    width: 2.6rem;
    height: 2.6rem;
    border-radius: 50%;
    background: var(--control);
    color: var(--secondary);
  }
  .alone .seat {
    background: var(--accent);
    color: var(--bg);
  }
  .invite > :global(svg) {
    margin-left: 0.4rem;
    color: var(--secondary);
  }
  code {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--secondary);
    font:
      600 0.9rem/1.35 Consolas,
      monospace;
    letter-spacing: 0.02em;
  }
  .popup {
    inset: auto;
    width: max-content;
    min-width: 14rem;
    max-width: min(24rem, 90vw);
    margin: 0.4rem 0 0;
    position-area: bottom span-right;
    position-try-fallbacks: flip-inline;
    color: var(--fg);
  }
  .popup:not(:popover-open) {
    display: none;
  }
  .popup button {
    gap: 0.8rem;
  }
  .spoken {
    position: absolute;
    clip-path: inset(50%);
  }
  @media (prefers-reduced-motion: no-preference) {
    .loading::before {
      animation: breathe 0.7s ease-in-out infinite alternate;
    }
  }
</style>
