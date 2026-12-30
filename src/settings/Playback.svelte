<script lang="ts">
  import { t } from '../lib/i18n'
  import { preferred } from '../lib/tracks'
  import { preferences } from '../state/preferences.svelte'
  import Segments from './Segments.svelte'
  import SpeedControl from './SpeedControl.svelte'
  import Toggle from './Toggle.svelte'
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
