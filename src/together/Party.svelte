<script lang="ts">
  import { DoorOpen, FolderOpen, LoaderCircle, Tv } from '@lucide/svelte'
  import { chooseFile } from '../commands/open'
  import { leaveRoom } from '../commands/room.svelte'
  import { t } from '../lib/i18n'
  import { library } from '../state/library.svelte'
  import { room } from '../state/room.svelte'
  import Knock from './Knock.svelte'
  import Options from './Options.svelte'
  import People from './People.svelte'
  import Picker from './Picker.svelte'
  import Queue from './Queue.svelte'
  import Reactions from './Reactions.svelte'
  import Stage from './Stage.svelte'

  let view = $derived(room.view!)
  let lost = $derived(view.status === 'lost')
  /** The episode that someone wants to leave behind, until there is another one. */
  let leaving = $state<number>()
  let adding = $state(false)
  let edit = $derived(!lost && (room.hosting || (view.editors ?? view.control) === 'everyone'))
  let queuing = $derived(adding && edit && !!view.queue)
  let changing = $derived(!!view.episode && leaving === view.episode.n)
  let picking = $derived(view.can && !lost && (!view.episode || changing))
  function finish() {
    adding = false
    leaving = undefined
  }
</script>

<div class="party">
  <div class="heading">
    <h1>{t('places.together')}</h1>
    <div class="actions">
      <Reactions />
      {#if room.hosting && !lost}<Options />{/if}
      <button class="btn" onclick={leaveRoom}><DoorOpen size={18} />{t('room.leave')}</button>
    </div>
  </div>
  <div aria-live="polite">
    {#if lost}<p class="lost"><LoaderCircle />{t('room.mood.lost')}</p>{/if}
    {#each room.hosting ? view.knocks : [] as knock (knock.id)}<Knock {knock} />{/each}
  </div>
  <People />
  {#if view.queue}
    <Queue
      {edit}
      {queuing}
      toggle={() => {
        if (queuing) finish()
        else adding = true
      }}
      {finish}
    />
  {:else if !lost}
    <p class="legacy">{t('room.queue.legacy')}</p>
  {/if}
  {#if (picking || queuing) && library.visible.length}
    <Picker {queuing} done={changing || queuing ? finish : undefined} />
  {:else if view.episode}
    <Stage change={view.can && !lost ? () => (leaving = view.episode!.n) : undefined} />
  {:else}
    <section class="empty">
      <Tv />
      {#if view.can}
        <h2>{t('room.pick.title')}</h2>
        <p>{t('room.pick.empty')}</p>
        <button class="btn primary" onclick={chooseFile}><FolderOpen />{t('actions.openFile')}</button>
      {:else}
        <h2>{t('room.idle.wait', { host: room.nameOf(view.host) })}</h2>
      {/if}
    </section>
  {/if}
</div>

<style>
  .party {
    display: flex;
    flex-direction: column;
    min-height: 100%;
  }
  .heading {
    flex: none;
    margin-block: 0.9rem 1rem;
  }
  .heading .actions {
    margin-left: auto;
  }
  .heading .actions > :global(.btn) {
    min-height: 2.5rem;
    padding-inline: 1rem;
    font-size: 0.96rem;
  }
  .lost {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    margin-bottom: 1rem;
    color: var(--alert);
    font-weight: 600;
  }
  .lost :global(svg) {
    animation: spin 1s linear infinite;
  }
  .legacy {
    margin: 0 0 1rem;
    font-size: 0.93rem;
  }
  .empty {
    flex: 1;
    min-height: 14rem;
    max-height: 40rem;
    border-radius: 1.06rem;
    background: color-mix(in srgb, var(--control) 52%, transparent);
  }
  /* In a small window the episode goes first. */
  @media (max-width: 900px) {
    .party:has(> :global(.hero)) > :global(ul) {
      order: 1;
      margin-block: 1.1rem 0;
    }
  }
</style>
