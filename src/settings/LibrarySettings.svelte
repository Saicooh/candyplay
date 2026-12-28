<script lang="ts">
  import { ChevronDown, Images, ScanSearch, ShieldCheck } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { artwork } from '../state/artwork.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import TmdbToken from './TmdbToken.svelte'
  import { lists } from '../state/tracking.svelte'
  import ListSync from './ListSync.svelte'
  import Toggle from './Toggle.svelte'
  import Updates from './Updates.svelte'
</script>

<!-- Un texto con los valores de sus huecos en negrita -->
{#snippet bold(text: string, values: Record<string, string>)}
  {#each text.split(/\{(\w+)\}/) as part, i}{#if i % 2}<b>{values[part]}</b>{:else}{part}{/if}{/each}
{/snippet}

<div class="settings-layout even">
  <section>
    <h2>{t('settings.library.info')}</h2>
    <Toggle
      name="metadata"
      title={t('settings.library.search')}
      note={t('settings.library.searchNote')}
    />
    {#if artwork.issue}<p role="status">{artwork.issue}</p>
    {:else if artwork.remaining}<p role="status">
        {t('settings.library.remaining', { n: artwork.remaining })}
      </p>{/if}
    <details class="fold">
      <summary><ScanSearch />{t('settings.library.fix')}<ChevronDown /></summary>
      <p>
        {@render bold(t('settings.library.fixNote'), {
          menu: '··· → ' + t('dialogs.match.title'),
          local: t('dialogs.match.onlyLocal'),
        })}
      </p>
    </details>
    <details class="fold">
      <summary><Images />{t('settings.library.images')}<ChevronDown /></summary>
      <p>
        {@render bold(t('settings.library.imagesNote'), {
          poster: 'poster.jpg',
          banner: 'banner.jpg',
          logo: 'logo.png',
        })}
      </p>
    </details>
    <details class="fold">
      <summary><ShieldCheck />{t('settings.library.privacy')}<ChevronDown /></summary>
      <p>{t('settings.library.privacyNote')}</p>
    </details>
    <Updates />
  </section>
  <section>
    <h2>{t('settings.library.providers')}</h2>
    <div class="provider">
      <div>
        <h3>AniList</h3>
        <small>{t('settings.library.anilistNote')}</small>
      </div>
      <small>{t('settings.library.standard')}</small>
    </div>
    <div class="provider">
      <div>
        <img src="/tmdb.svg" alt="TMDB" width="96" />
        <small>{t('settings.library.tmdbNote')}</small>
      </div>
      {#if preferences.tokenDraft !== undefined}<small>{t('settings.library.unsaved')}</small>
      {:else if !artwork.tmdb}<small>{t('settings.library.optional')}</small>
      {:else if preferences.tokenSource === 'environment'}<small
          >{t('settings.library.environment')}</small
        >
      {:else}<small class="configured">{t('settings.library.tokenSaved')}</small>{/if}
    </div>
    {#if native}
      <TmdbToken />
    {:else}
      <p>{t('settings.library.onlyWindows')}</p>
    {/if}
    <small class="credit" lang="en"
      >This product uses the TMDB API but is not endorsed or certified by TMDB.</small
    >
    {#if native}
      <div class="tracking">
        <h2>{t('tracking.title')}</h2>
        <small>{t('tracking.note')}</small>
        {#each lists as list}
          <ListSync {list} />
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .tracking {
    margin-top: 1.35rem;
    border-top: 1px solid var(--line);
    padding-top: 1.15rem;
  }
  .tracking small {
    display: block;
    margin-top: 0.4rem;
    line-height: 1.5;
  }
  .provider {
    display: flex;
    align-items: baseline;
    gap: 1rem;
    justify-content: space-between;
    padding-block: 0.85rem;
    min-height: clamp(4.1rem, 7.6vh, 5rem);
  }
  .provider + .provider {
    border-top: 1px solid var(--line);
  }
  .provider > small {
    flex: none;
    font-size: 0.87rem;
  }
  .configured {
    color: var(--info);
  }
  .provider div small {
    display: block;
    margin-top: 0.32rem;
  }
  .credit {
    display: block;
    font-size: 0.83rem;
    line-height: 1.5;
  }
  p {
    line-height: 1.55;
    color: var(--secondary);
    margin: 0.6rem 0 1rem;
  }
  b {
    font-weight: 600;
    color: var(--fg);
  }
</style>
