<script lang="ts">
  import { CloudUpload, Dices, History, ListChecks } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { highlights, type Highlight } from '../lib/news'
  import ResourceLink from '../settings/ResourceLink.svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  import NewsPreview from './NewsPreview.svelte'

  const icons = { lists: ListChecks, roulette: Dices, sync: CloudUpload, copies: History }
  const entries = highlights.map((name) => ({ name, icon: icons[name] }))
  let chosen = $state<Highlight>(highlights[0])
  // The wheel needs a library to choose from.
  let usable = $derived(chosen !== 'roulette' || library.visible.length > 0)
  function visit() {
    if (chosen === 'roulette') return void dialogs.show('roulette')
    dialogs.close()
    if (chosen === 'lists') router.go('lists')
    else if (chosen === 'sync') router.go('settings', 'integrations')
    else router.go('history')
  }
</script>

<div class="news">
  <div class="highlights">
    {#each entries as { name, icon: Icon }}
      <button aria-current={name === chosen ? 'true' : undefined} onclick={() => (chosen = name)}>
        <Icon />{t(`news.${name}.title`)}
      </button>
    {/each}
  </div>
  <div class="shown">
    <div class="stage" inert aria-hidden="true">
      {#key chosen}<NewsPreview name={chosen} />{/key}
    </div>
    <div aria-live="polite" aria-atomic="true">
      <h2>{t(`news.${chosen}.title`)}</h2>
      <p>{t(`news.${chosen}.text`)}</p>
    </div>
  </div>
</div>
<div class="actions">
  <ResourceLink target="release" title={t('settings.about.release')} />
  <button class="btn plain" onclick={dialogs.close}>{t('settings.footer.done')}</button>
  {#if usable}
    <button class="btn primary" onclick={visit}>{t(`news.${chosen}.open`)}</button>
  {/if}
</div>

<style>
  .news {
    display: grid;
    grid-template-columns: 13.5rem minmax(0, 1fr);
    gap: 1.6rem;
  }
  .highlights {
    display: grid;
    align-content: start;
    gap: 0.4rem;
  }
  .highlights button {
    justify-content: start;
    text-align: left;
    gap: 0.85rem;
    min-height: 3.2rem;
    padding: 0.5rem 0.95rem;
    border-radius: 0.7rem;
    color: var(--secondary);
  }
  .highlights button:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .highlights button[aria-current] {
    background: var(--active);
    color: var(--accent);
    font-weight: 600;
  }
  .shown {
    min-width: 0;
  }
  .stage {
    position: relative;
    height: min(21rem, 44dvh);
    border: 1px solid var(--line);
    border-radius: 0.85rem;
    overflow: hidden;
    background: radial-gradient(
      circle at 0 0,
      color-mix(in srgb, var(--pink) 26%, var(--panel)),
      var(--panel) 62%
    );
  }
  h2 {
    margin-top: 1.2rem;
  }
  p {
    margin: 0.4rem 0 1.2rem;
    line-height: 1.55;
    min-height: 3.1em;
  }
  .actions {
    flex-wrap: wrap;
  }
  .actions > :global(:first-child) {
    margin-right: auto;
  }
  @media (max-width: 760px) {
    .news {
      grid-template-columns: minmax(0, 1fr);
      gap: 1rem;
    }
    .highlights {
      grid-template-columns: 1fr 1fr;
    }
    .highlights button {
      min-height: 2.6rem;
    }
    .stage {
      height: min(19rem, 31dvh);
    }
    h2 {
      margin-top: 0.9rem;
    }
  }
</style>
