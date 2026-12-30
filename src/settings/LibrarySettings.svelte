<script lang="ts">
  import { t } from '../lib/i18n'
  import { artwork } from '../state/artwork.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import LibraryPreview from './LibraryPreview.svelte'
  import Segments from './Segments.svelte'
  import TmdbToken from './TmdbToken.svelte'
  import Toggle from './Toggle.svelte'
  const thumbs: [string, string][] = [
    ['local', t('settings.playback.thumbsLocal')],
    ['always', t('settings.playback.thumbsAlways')],
    ['never', t('settings.playback.thumbsNever')],
  ]
  let prefs = $derived(preferences.draft!)
</script>

<div class="settings-layout">
  <section>
    <Toggle
      name="metadata"
      title={t('settings.library.search')}
      note={t('settings.library.searchNote')}
    />
    {#if prefs.metadata}
      <Toggle
        name="episodeTags"
        title={t('settings.library.tags')}
        note={t('settings.library.tagsNote')}
      />
    {/if}
    <Toggle name="episodeAlerts" title={t('settings.library.alerts')} note={t('settings.library.alertsNote')} />
    {#if artwork.issue}<p role="status">{artwork.issue}</p>
    {:else if artwork.remaining}<p role="status">
        {t('settings.library.remaining', { n: artwork.remaining })}
      </p>{/if}
    <Toggle
      name="spoilers"
      title={t('settings.playback.spoilers')}
      note={t('settings.playback.spoilersNote')}
    />
    <div class="choice">
      {t('settings.playback.thumbs')}
      <Segments label={t('settings.playback.thumbs')} options={thumbs} bind:value={prefs.thumbs} />
    </div>
    <hr />
    <h2>{t('settings.library.providers')}</h2>
    <div class="provider">
      <h3><img src="/anilist.png" alt="" />AniList</h3>
      <small>{t('settings.library.standard')}</small>
      <small class="note">{t('settings.library.anilistNote')}</small>
    </div>
    <div class="provider">
      <h3><img src="/tmdb.svg" alt="TMDB" /></h3>
      {#if preferences.tokenDraft !== undefined}<small>{t('settings.library.unsaved')}</small>
      {:else if !artwork.tmdb}<small>{t('settings.library.optional')}</small>
      {:else if preferences.tokenSource === 'environment'}<small
          >{t('settings.library.environment')}</small
        >
      {:else}<small class="configured">{t('settings.library.tokenSaved')}</small>{/if}
      <small class="note">{t('settings.library.tmdbNote')}</small>
    </div>
    {#if native}
      <TmdbToken />
    {:else}
      <p>{t('settings.library.onlyWindows')}</p>
    {/if}
    <small class="credit" lang="en"
      >This product uses the TMDB API but is not endorsed or certified by TMDB.</small
    >
  </section>
  <section>
    <h2>{t('settings.preview.title')}</h2>
    <LibraryPreview {prefs} />
  </section>
</div>

<style>
  .choice {
    margin-top: 1.1rem;
    font-weight: 600;
  }
  .provider {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.2rem 1rem;
    margin-bottom: 1.1rem;
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    min-height: 1.6rem;
  }
  h3 img {
    height: 1.5rem;
    border-radius: 0.35rem;
  }
  h3 img[alt='TMDB'] {
    height: auto;
    width: 6rem;
    border-radius: 0;
  }
  .note {
    grid-column: 1 / -1;
  }
  .configured {
    color: var(--info);
  }
  .credit {
    display: block;
    font-size: 0.83rem;
    line-height: 1.5;
  }
  p {
    line-height: 1.55;
    color: var(--secondary);
    margin: 0.4rem 0 0.8rem;
  }
</style>
