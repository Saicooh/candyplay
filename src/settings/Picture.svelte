<script lang="ts">
  import { ChevronDown, SlidersHorizontal } from '@lucide/svelte'
  import { equipment } from '../commands/measure.svelte'
  import { t } from '../lib/i18n'
  import { describe, scaleNotes, scales } from '../lib/picture'
  import { keyCaps } from '../lib/shortcuts'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import ResourceLink from './ResourceLink.svelte'
  import Toggle from './Toggle.svelte'
  import Tuning from './Tuning.svelte'

  let prefs = $derived(preferences.draft!)
  const [beforeKeys, afterKeys] = t('settings.playback.smoothNote').split('{keys}')
  let checking = $state(native && !equipment.lossless)
  let engine = $derived(equipment.lossless)
  let unavailable = $derived.by(() => {
    if (!native) return t('settings.playback.lsPreview')
    if (!engine) return t('settings.playback.lsUnknown')
    if (!engine.supported)
      return t(
        engine.installed ? 'settings.playback.losslessUnsupported' : 'settings.playback.lsUnsupported',
      )
    return t('settings.playback.losslessMissing')
  })
  equipment.look()
  equipment.find().finally(() => (checking = false))
</script>

<div class="settings-layout even">
  <section>
    <h2>{t('player.titles.smooth')}</h2>
    <label>
      {t('settings.playback.mode')}<select bind:value={prefs.smooth}>
        <option value={false}>{t('player.modes.original')}</option>
        <option value={true}>{t('player.modes.smooth')}</option>
      </select>
    </label>

    <div class="method" role="status">
      {#if !prefs.smooth}
        <strong>{t('player.modes.original')}</strong>
        <p>{t('settings.playback.smoothOff')}</p>
      {:else if checking}
        <span class="skeleton">{t('settings.playback.lsChecking')}</span>
      {:else}
        <strong
          >{t(
            equipment.generates ? 'settings.playback.smoothLs' : 'settings.playback.smoothMpv',
          )}</strong
        >
        <p>{t(equipment.generates ? 'settings.playback.generator' : 'settings.playback.blend')}</p>
      {/if}
    </div>
    {#if !checking && engine?.installed && engine.supported}
      <Toggle
        name="lossless"
        title={t('settings.playback.lossless')}
        note={t('settings.playback.losslessNote')}
      />
      {#if prefs.lossless}
        <details class="fold">
          <summary><SlidersHorizontal />{t('player.smooth.options')}<ChevronDown /></summary>
          <Tuning engine="lsfg" name="Lossless Scaling" />
        </details>
      {/if}
    {:else if !checking}
      <div class="availability">
        <h3>Lossless Scaling</h3>
        <p>{unavailable}</p>
        {#if !native || (engine?.supported && !engine.installed)}
          <ResourceLink target="steam" title={t('settings.playback.lsSteam')} />
        {/if}
      </div>
    {/if}
    <Toggle name="fps" title={t('settings.playback.fps')} note={t('settings.playback.fpsNote')} />
    <p>
      {beforeKeys}<kbd
        >{keyCaps(prefs.keys.compare).join(' + ') ||
          `${t('player.titles.more')} → ${t('player.titles.smooth')}`}</kbd
      >{afterKeys}
    </p>
  </section>
  <section>
    <h2>{t('settings.playback.quality')}</h2>
    <label>
      <span>{t('settings.playback.scale')}<small>{scaleNotes[prefs.scale]}</small></span>
      <select bind:value={prefs.scale}>
        {#each Object.entries(scales) as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </label>
    <Tuning engine={prefs.scale} name={scales[prefs.scale]} />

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
  </section>
</div>

<style>
  .method {
    background: var(--active);
    padding: 1rem 1.15rem;
    border-radius: 0.75rem;
    margin-block: 1rem 0.4rem;
  }
  strong {
    color: var(--accent);
    font-weight: 600;
  }
  p {
    font-size: 0.95rem;
    color: var(--secondary);
    line-height: 1.55;
    margin: 1rem 0;
  }
  .method p,
  .availability p {
    margin: 0.25rem 0 0;
  }
  .availability {
    padding-block: 1.2rem;
    border-bottom: 1px solid var(--line);
  }
  .line {
    flex-wrap: wrap;
    gap: 0.8rem;
  }
  .line span {
    flex: 1 1 12rem;
  }
  .line .btn {
    padding-inline: 1rem;
  }
</style>
