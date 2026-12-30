<script lang="ts">
  import { leaveRoom } from '../commands/room.svelte'
  import { t } from '../lib/i18n'
  import { room } from '../state/room.svelte'
  import Face from './Face.svelte'
  let knocking = $derived(room.view?.status === 'knocking')
</script>

<div class="empty">
  <div class="rings" style:--tone={room.card.color}>
    <i></i><i></i><i></i>
    <Face who={room.card} size={6.4} />
  </div>
  <div role="status">
    <h2>
      {t(
        knocking
          ? 'room.entering.knocking'
          : room.entering === 'create'
            ? 'room.entering.creating'
            : 'room.entering.connecting',
      )}
    </h2>
    {#if knocking}<p>{t('room.entering.knockingText')}</p>{/if}
  </div>
  <button class="btn" onclick={leaveRoom}>{t('common.cancel')}</button>
</div>

<style>
  .empty {
    min-height: 100%;
    gap: 1.4rem;
  }
  .empty p {
    margin-top: 0.4rem;
    font-size: 1.04rem;
  }
  .rings {
    position: relative;
    display: grid;
    place-items: center;
    width: 15rem;
    height: 15rem;
  }
  i {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: color-mix(in srgb, var(--tone) 14%, transparent);
  }
  i:nth-child(1) {
    inset: 28%;
  }
  i:nth-child(2) {
    inset: 14%;
  }
  .rings :global(span) {
    position: relative;
  }
  @media (prefers-reduced-motion: no-preference) {
    i {
      animation: ring 2.6s ease-in-out infinite;
    }
    i:nth-child(2) {
      animation-delay: 0.22s;
    }
    i:nth-child(3) {
      animation-delay: 0.44s;
    }
    @keyframes ring {
      0%,
      100% {
        opacity: 1;
        transform: scale(1);
      }
      50% {
        opacity: 0.4;
        transform: scale(0.93);
      }
    }
  }
  @media (max-height: 620px) {
    .rings {
      zoom: 0.75;
    }
    .empty {
      gap: 0.8rem;
    }
  }
</style>
