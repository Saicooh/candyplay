<script lang="ts">
  import { Check, X } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import type { Knock } from '../lib/rooms'
  import { unfold } from '../parts/motion'
  import { room } from '../state/room.svelte'
  import Face from './Face.svelte'
  let { knock }: { knock: Knock } = $props()
  const answer = (type: 'admit' | 'deny') => room.send({ type, id: knock.id })
</script>

<div class="knock" transition:unfold>
  <Face who={knock} size={2.7} />
  <p class="grow">{t('room.knock.text', { name: knock.name })}</p>
  <button class="btn primary" onclick={() => answer('admit')}
    ><Check size={18} />{t('room.knock.admit')}</button
  >
  <button class="btn" onclick={() => answer('deny')}><X size={18} />{t('room.knock.deny')}</button>
</div>

<style>
  .knock {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.75rem;
    margin-bottom: 1rem;
    padding: 0.75rem 0.9rem;
    border-radius: 1rem;
    background: var(--active);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 40%, transparent);
  }
  .grow {
    flex: 1 1 11rem;
    color: var(--fg);
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .btn {
    min-height: 2.45rem;
    padding-inline: 1rem;
    font-size: 0.96rem;
  }
</style>
