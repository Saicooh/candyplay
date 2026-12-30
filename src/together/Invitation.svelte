<script lang="ts">
  import { Check, Copy, Link } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { notices } from '../state/notices.svelte'
  import { room } from '../state/room.svelte'

  let view = $derived(room.view!)
  let done = $state('')
  async function copy(text: string) {
    try {
      await navigator.clipboard.writeText(text)
      done = text
      setTimeout(() => done === text && (done = ''), 2200)
    } catch (e) {
      notices.fail(e)
    }
  }
</script>

{#if view.link}
  <section aria-label={t('room.invite.title')}>
    <h3>{t('room.invite.title')}</h3>
    {#if view.door === 'closed'}
      <p>{t('room.invite.closed')}</p>
    {:else}
      <!-- A code written by hand only leads to the usual server. -->
      {#if room.common}<code>{view.code}</code>{/if}
      <div class="actions" aria-live="polite">
        <button class={['btn', { primary: view.people.length < 2 }]} onclick={() => copy(view.link)}>
          {#if done === view.link}<Check size={18} />{t('room.invite.copied')}
          {:else}<Link size={18} />{t('room.invite.link')}{/if}
        </button>
        {#if room.common}
          <button class="btn" onclick={() => copy(view.code)}>
            {#if done === view.code}<Check size={18} />{t('room.invite.copied')}
            {:else}<Copy size={18} />{t('room.invite.code')}{/if}
          </button>
        {/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  section {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.7rem 1.2rem;
    margin-top: 1.2rem;
    min-height: 2.6rem;
  }
  code {
    font:
      600 1.08rem/1 Consolas,
      monospace;
    letter-spacing: 0.04em;
    color: var(--secondary);
    user-select: text;
  }
  .actions {
    margin-left: auto;
  }
  .btn {
    min-width: 10rem;
    min-height: 2.6rem;
    padding-inline: 1rem;
    font-size: 0.96rem;
  }
  @media (max-width: 735px) {
    .actions {
      margin-left: 0;
    }
  }
</style>
