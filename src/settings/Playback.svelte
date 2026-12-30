<script lang="ts">
  import { t } from '../lib/i18n'
  import { preferred } from '../lib/tracks'
  import { preferences } from '../state/preferences.svelte'
  import Segments from './Segments.svelte'
  import SpeedControl from './SpeedControl.svelte'
  import Toggle from './Toggle.svelte'
  const chapterKeys = ['introWords', 'endingWords', 'previewWords', 'recapWords'] as const
  let prefs = $derived(preferences.draft!)
</script>

<div class="settings-layout even">
  <section>
    <h2>{t('settings.playback.episodes')}</h2>
    <Toggle name="resume" title={t('settings.playback.resume')} />
    <Toggle
      name="autoNext"
      title={t('settings.playback.autoNext')}
      note={t('settings.playback.autoNextNote')}
    />
    {#if prefs.autoNext}
      <Toggle
        name="skipExtras"
        title={t('settings.playback.skipExtras')}
        note={t('settings.playback.skipExtrasNote')}
      />
    {/if}
    <Toggle name="skipIntro" title={t('settings.playback.skipIntro')} />
    {#if prefs.skipIntro}
      <details class="box chapters">
        <summary>{t('one.chapters')}</summary>
        <p>{t('one.chapterHint')}</p>
        {#each chapterKeys as key}
          <label
            >{t(`one.${key}`)}
            <input maxlength="240" bind:value={prefs[key]} />
          </label>
        {/each}
      </details>
    {/if}
    <Toggle name="fullscreen" title={t('settings.playback.fullscreen')} />
    <Toggle
      name="remember"
      title={t('settings.playback.remember')}
      note={t('settings.playback.rememberNote')}
    />
  </section>
  <section>
    <h2>{t('settings.playback.picture')}</h2>
    <label>
      {t('settings.playback.audio')}<select bind:value={prefs.audio}>
        {#each Object.entries(preferred) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <label>
      {t('settings.playback.volume')}<span class="range">
        <input type="range" bind:value={prefs.volume} max="100" min="0" />{t('settings.percent', {
          n: prefs.volume,
        })}
      </span>
    </label>
    <SpeedControl bind:value={prefs.speed} />
  </section>
</div>
<section class="settings-more">
  <h2>{t('settings.playback.keyboard')}</h2>
  <div class="boxes">
    <div class="box">
      <h3>{t('settings.playback.seek')}</h3>
      <Segments
        label={t('settings.playback.seek')}
        options={[5, 10, 15, 30, 60].map((n) => [n, t('player.units.seconds', { n })])}
        bind:value={prefs.seek}
      />
    </div>
    <div class="box">
      <h3>{t('settings.playback.mediaKeys')}</h3>
      <select class="wide" aria-label={t('settings.playback.mediaKeys')} bind:value={prefs.mediaKeys}>
        <option value="episode">{t('settings.playback.mediaEpisode')}</option>
        <option value="seek">{t('settings.playback.mediaSeek', { n: prefs.seek })}</option>
        <option value="off">{t('settings.playback.mediaOff')}</option>
      </select>
    </div>
    <div class="box">
      <Toggle
        name="announce"
        title={t('settings.playback.announce')}
        note={t('settings.playback.announceNote')}
      />
    </div>
  </div>
</section>

<style>
  .chapters summary {
    cursor: pointer;
    font-weight: 600;
  }
  .chapters label {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-content: stretch;
    width: 100%;
    gap: 4px;
    margin: 10px 0;
  }
  .chapters input {
    min-width: 0;
    width: 100%;
    user-select: text;
    padding: 0 0.85rem;
    height: 2.7rem;
    background: var(--control);
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    font-weight: 400;
  }
  .chapters p {
    font-size: 13px;
    line-height: 1.45;
  }
</style>
