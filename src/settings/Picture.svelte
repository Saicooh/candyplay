<script lang="ts">
  import { ChevronDown, SlidersHorizontal } from '@lucide/svelte'
  import { equipment } from '../commands/measure.svelte'
  import { t } from '../lib/i18n'
  import { describe, scaleNotes, scales } from '../lib/picture'
  import { keyCaps } from '../lib/shortcuts'
  import { dialogs } from '../state/dialogs.svelte'
  import { native } from '../state/native'
  import { unfold } from '../parts/motion'
  import { preferences } from '../state/preferences.svelte'
  import ResourceLink from './ResourceLink.svelte'
  import Toggle from './Toggle.svelte'
  import Tuning from './Tuning.svelte'

  let prefs = $derived(preferences.draft!)
  const [beforeKeys, afterKeys] = t('settings.playback.smoothNote').split('{keys}')
  let checking = $state(native && !equipment.lossless)
  let engine = $derived(equipment.lossless)
  let generates = $derived(prefs.lossless && !!engine?.installed && engine.supported)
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
    <div class="ways" role="radiogroup" aria-label={t('settings.playback.mode')}>
      <label class="box">
        <span class="trail" aria-hidden="true">
          {#each { length: 4 }, i}<i style:left={(i / 3) * 100 + '%'} style:opacity={(i + 1) / 4}
            ></i>{/each}
        </span>
        <span class="way">
          <input type="radio" name="smooth" value={false} bind:group={prefs.smooth} />
          {t('player.modes.original')}
        </span>
      </label>
      <label class="box">
        <span class="trail" aria-hidden="true">
          {#each { length: 13 }, i}<i style:left={(i / 12) * 100 + '%'} style:opacity={(i + 1) / 13}
            ></i>{/each}
        </span>
        <span class="way">
          <input type="radio" name="smooth" value={true} bind:group={prefs.smooth} />
          {#if checking}{t('player.modes.smooth')}
          {:else}{t(generates ? 'settings.playback.smoothLs' : 'settings.playback.smoothMpv')}{/if}
        </span>
        {#if checking}
          <small role="status"><span class="skeleton">{t('settings.playback.lsChecking')}</span></small>
        {/if}
      </label>
    </div>
    {#if !checking && engine?.installed && engine.supported}
      <Toggle
        name="lossless"
        title={t('settings.playback.lossless')}
        note={t('settings.playback.losslessNote')}
      />
      {#if prefs.lossless}
        <div transition:unfold>
          <details class="fold">
            <summary><SlidersHorizontal />{t('player.smooth.options')}<ChevronDown /></summary>
            <Tuning engine="lsfg" name="Lossless Scaling" />
          </details>
        </div>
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
    <label class="described"
      ><span>{t('player.tools.deband')}<small>{t('player.tools.debandNote')}</small></span>
      <select bind:value={prefs.deband}>
        {#each [0, 1, 2, 3] as const as level}<option value={level}
            >{t(`player.tools.level${level}`)}</option
          >{/each}
      </select>
    </label>
    <Toggle name="fps" title={t('settings.playback.fps')} />
    <p>
      {beforeKeys}<kbd
        >{keyCaps(prefs.keys.compare).join(' + ') ||
          `${t('player.titles.more')} → ${t('player.titles.smooth')}`}</kbd
      >{afterKeys}
    </p>
  </section>
  <section>
    <h2>{t('settings.playback.quality')}</h2>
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
    <h3>{t('settings.playback.scale')}</h3>
    <div class="scales" role="radiogroup" aria-label={t('settings.playback.scale')}>
      {#each Object.entries(scales) as [id, name] (id)}
        <label>
          <input type="radio" name="scale" value={id} bind:group={prefs.scale} />
          <span>{name}<small>{scaleNotes[id]}</small></span>
        </label>
        {#if id === prefs.scale}<div transition:unfold><Tuning engine={id} {name} /></div>{/if}
      {/each}
    </div>
  </section>
</div>

<style>
  .ways {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1rem;
    margin-bottom: 0.6rem;
  }
  .ways label {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: start;
    gap: 0.35rem;
    margin: 0;
  }
  .ways label:has(:checked),
  .scales label:has(:checked) {
    background: var(--active);
  }
  .ways label:has(:checked) {
    border-color: var(--accent);
  }
  .ways small {
    margin: 0;
  }
  .way {
    display: flex;
    align-items: center;
    gap: 0.7rem;
  }
  .trail {
    position: relative;
    height: 1.5rem;
    margin: 0.35rem 1.5rem 0.95rem 0;
  }
  .trail i {
    position: absolute;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: 50%;
    background: var(--accent);
  }
  .scales label {
    justify-content: start;
    gap: 1rem;
    min-height: 0;
    margin: 0;
    padding: 0.55rem 0.8rem;
    border-radius: 0.65rem;
  }
  .scales label:not(:has(:checked)):hover {
    background: var(--control);
  }
  .scales small {
    margin-top: 0.1rem;
  }
  .scales :global(.tuning) {
    padding-right: 0.8rem;
    margin-bottom: 0.4rem;
  }
  section > h3 {
    margin: 1.3rem 0 0.6rem;
  }
  p {
    font-size: 0.95rem;
    color: var(--secondary);
    line-height: 1.55;
    margin: 1rem 0;
  }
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
