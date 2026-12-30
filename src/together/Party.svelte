<script lang="ts">
  import { DoorClosed, DoorOpen } from '@lucide/svelte'
  import { leaveRoom } from '../commands/room.svelte'
  import { t } from '../lib/i18n'
  import Carousel from '../parts/Carousel.svelte'
  import ResumeCard from '../parts/ResumeCard.svelte'
  import Segments from '../settings/Segments.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { room } from '../state/room.svelte'
  import { router } from '../state/router.svelte'
  import Chat from './Chat.svelte'
  import { controls, doors } from './choices'
  import Invitation from './Invitation.svelte'
  import Knock from './Knock.svelte'
  import People from './People.svelte'
  import Stage from './Stage.svelte'

  let view = $derived(room.view!)
  let lost = $derived(view.status === 'lost')
  let choices = $derived.by(() => {
    if (!view.can || lost) return []
    const current = room.copy && library.ownerOf(room.copy.media)
    const at = (status: string) => library.visible.filter((s) => s.status === status && s !== current)
    return [...at('watching'), ...at('pending')].slice(0, 12)
  })
</script>

<div class="party">
  <div class="top">
    <div class="heading">
      <h1>{t('places.together')}</h1>
      <span>{t('room.people', { n: view.people.length })}</span>
      <div class="actions">
        {#if room.hosting}
          <button class="btn plain" onclick={() => dialogs.show('roomEnd')}
            ><DoorClosed size={18} />{t('room.end')}</button
          >
        {/if}
        <button class="btn" onclick={leaveRoom}><DoorOpen size={18} />{t('room.leave')}</button>
      </div>
    </div>
    <div aria-live="polite">
      {#each room.hosting ? view.knocks : [] as knock (knock.id)}<Knock {knock} />{/each}
    </div>
    <Stage />
    <People />
    <Invitation />
  </div>
  <Chat />
  <div class="more">
    {#if choices.length}
      <Carousel
        wide
        title={t(view.episode ? 'room.change' : 'room.choose')}
        action={t('places.library')}
        open={() => router.go('library')}
      >
        {#each choices as s (s.title)}<ResumeCard {s} />{/each}
      </Carousel>
    {/if}
    {#if room.hosting && !lost}
      <section class="rules" aria-label={t('room.options')}>
        <div>
          <h3>{t('room.door.title')}</h3>
          <Segments
            label={t('room.door.title')}
            options={doors()}
            bind:value={() => view.door, (door) => void room.send({ type: 'room', door })}
          />
        </div>
        <div>
          <h3>{t('room.control.title')}</h3>
          <Segments
            label={t('room.control.title')}
            options={controls()}
            bind:value={() => view.control, (control) => void room.send({ type: 'room', control })}
          />
        </div>
        {#if view.episode && view.phase !== 'playing' && view.phase !== 'waiting'}
          <div>
            <h3>{t('room.check.title')}</h3>
            <Segments
              label={t('room.check.title')}
              options={[
                [0, t('room.check.off')],
                [1, t('room.check.on')],
              ]}
              bind:value={() => Number(view.check), (on) => void room.send({ type: 'check', on: !!on })}
            />
          </div>
        {/if}
      </section>
    {/if}
  </div>
</div>

<style>
  .party {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(18.5rem, 25vw, 25rem);
    /* The chat takes both rows. */
    grid-template-rows: auto 1fr;
    column-gap: clamp(1.2rem, 2vw, 2rem);
    align-items: start;
  }
  .top,
  .more {
    min-width: 0;
  }
  .heading {
    margin-block: 0.75rem 1rem;
    gap: 1rem;
  }
  .heading .actions {
    margin-left: auto;
  }
  .heading .btn {
    min-height: 2.5rem;
    padding-inline: 1rem;
    font-size: 0.96rem;
  }
  .rules {
    display: flex;
    flex-wrap: wrap;
    gap: 1.4rem 2rem;
    margin-top: 1.9rem;
    padding-top: 1.5rem;
    border-top: 1px solid var(--line);
  }
  .rules div {
    flex: 1 1 18rem;
  }
  .rules div:first-child {
    flex-basis: 24rem;
  }
  h3 {
    margin-bottom: 0.65rem;
    font-size: 1.02rem;
  }
  .rules :global(button) {
    min-height: 2.65rem;
    font-size: 0.96rem;
  }
  @media (max-width: 900px) {
    .party {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto;
    }
    .heading {
      flex-wrap: wrap;
      gap: 0.4rem 1rem;
    }
  }
</style>
