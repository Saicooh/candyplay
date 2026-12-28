<script lang="ts">
  import { ChevronDown, Keyboard, SlidersHorizontal } from '@lucide/svelte'
  import { equipment } from '../commands/measure.svelte'
  import { decimal, t } from '../lib/i18n'
  import { describe, scaleNotes, scales } from '../lib/picture'
  import { keyCaps } from '../lib/shortcuts'
  import { preferred } from '../lib/tracks'
  import { dialogs } from '../state/dialogs.svelte'
  import { preferences } from '../state/preferences.svelte'
  import Discord from './Discord.svelte'
  import Toggle from './Toggle.svelte'
  import Tuning from './Tuning.svelte'
  let prefs = $derived(preferences.draft!)
  const [beforeKeys, afterKeys] = t('settings.playback.smoothNote').split('{keys}')
  equipment.look()
  equipment.find()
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
    <Toggle name="skipIntro" title={t('settings.playback.skipIntro')} />
    <Toggle
      name="spoilers"
      title={t('settings.playback.spoilers')}
      note={t('settings.playback.spoilersNote')}
    />
    <Toggle name="fullscreen" title={t('settings.playback.fullscreen')} />
    <Toggle
      name="remember"
      title={t('settings.playback.remember')}
      note={t('settings.playback.rememberNote')}
    />
    <Discord />
    <details class="fold">
      <summary><Keyboard />{t('settings.playback.keyboard')}<ChevronDown /></summary>
      <label>
        {t('settings.playback.seek')}<select bind:value={prefs.seek}>
          {#each [5, 10, 15, 30, 60] as n}<option value={n}>
              {t('settings.seconds', { n })}
            </option>{/each}
        </select>
      </label>
      <label>
        {t('settings.playback.mediaKeys')}<select bind:value={prefs.mediaKeys}>
          <option value="episode">{t('settings.playback.mediaEpisode')}</option>
          <option value="seek">{t('settings.playback.mediaSeek', { n: prefs.seek })}</option>
          <option value="off">{t('settings.playback.mediaOff')}</option>
        </select>
      </label>
      <Toggle
        name="announce"
        title={t('settings.playback.announce')}
        note={t('settings.playback.announceNote')}
      />
    </details>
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
    <label>
      {t('settings.playback.speed')}<select bind:value={prefs.speed}>
        {#each [0.75, 1, 1.25, 1.5, 1.75, 2] as n}<option value={n}>{decimal(n)}×</option>{/each}
      </select>
    </label>
    <label>
      {t('settings.playback.mode')}<select bind:value={prefs.smooth}>
        <option value={false}>{t('player.modes.original')}</option>
        <option value={true}>{t('player.modes.smooth')}</option>
      </select>
    </label>
    <label>
      {t('settings.playback.thumbs')}<select bind:value={prefs.thumbs}>
        <option value="local">{t('settings.playback.thumbsLocal')}</option>
        <option value="always">{t('settings.playback.thumbsAlways')}</option>
        <option value="never">{t('settings.playback.thumbsNever')}</option>
      </select>
    </label>
    <div class="described line">
      <span>
        {t('settings.playback.measure')}
        {#if equipment.changed}<small>{t('settings.playback.measureChanged')}</small>
        {:else if equipment.measured}<small>
            {t('settings.playback.measured', { screen: describe(equipment.measured) })}
          </small>{/if}
      </span>
      <button class="btn outline" onclick={() => dialogs.show('measure')}>
        {t(equipment.measured ? 'settings.playback.measureAgain' : 'settings.playback.measureStart')}
      </button>
    </div>
    <details class="fold">
      <summary><SlidersHorizontal />{t('settings.playback.scaling')}<ChevronDown /></summary>
      <label>
        <span>{t('settings.playback.scale')}<small>{scaleNotes[prefs.scale]}</small></span>
        <select bind:value={prefs.scale}>
          {#each Object.entries(scales) as [v, n]}<option value={v}>{n}</option>{/each}
        </select>
      </label>
      <Tuning engine={prefs.scale} name={scales[prefs.scale]} />
      {#if equipment.lossless?.installed && equipment.lossless.supported}
        <Toggle
          name="lossless"
          title={t('settings.playback.lossless')}
          note={t('settings.playback.losslessNote')}
        />
        {#if prefs.lossless}<Tuning engine="lsfg" name="Lossless Scaling" />{/if}
      {:else if equipment.lossless?.installed}
        <p>{t('settings.playback.losslessUnsupported')}</p>
      {:else if equipment.lossless?.supported}
        <p>{t('settings.playback.losslessMissing')}</p>
      {/if}
      <Toggle name="fps" title={t('settings.playback.fps')} note={t('settings.playback.fpsNote')} />
      <p>
        {beforeKeys}<kbd
          >{keyCaps(prefs.keys.compare).join(' + ') ||
            `${t('player.titles.more')} → ${t('player.titles.smooth')}`}</kbd
        >{afterKeys}
      </p>
    </details>
  </section>
</div>
