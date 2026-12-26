<script lang="ts">
  import {
    ArrowLeft,
    Camera,
    ChevronDown,
    ChevronUp,
    Equal,
    Gauge,
    ListVideo,
    GripVertical,
    Maximize,
    Moon,
    PictureInPicture2,
    Plus,
    SkipForward,
    X,
  } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { controlNames, skins } from '../lib/settings'
  import { preferences } from '../state/preferences.svelte'
  import PlayerPreview from './PlayerPreview.svelte'
  let { onclose }: { onclose: () => void } = $props()
  const icons: Record<string, typeof Moon> = {
    next: SkipForward,
    smooth: Moon,
    speed: Gauge,
    full: Maximize,
    shot: Camera,
    list: ListVideo,
    float: PictureInPicture2,
  }
  let dragged = -1
  let prefs = $derived(preferences.draft!)
  let skin = $derived(prefs.skinAuto ? (preferences.light ? 'sakura' : 'midnight') : prefs.skin)
  function move(from: number, to: number) {
    if (from < 0 || to < 0 || to >= prefs.controls.length) return
    const [v] = prefs.controls.splice(from, 1)
    prefs.controls.splice(to, 0, v)
  }
</script>

<button class="back" onclick={onclose}><ArrowLeft />{t('settings.sections.appearance')}</button>
<div class="settings-layout">
  <section>
    <h2>{t('settings.appearance.customize')}</h2>
    <div class="field group">
      <h3>{t('settings.appearance.controls.visible')}</h3>
      {t('settings.appearance.controls.count', {
        shown: prefs.controls.length,
        total: Object.keys(controlNames).length,
      })}
    </div>
    {#each prefs.controls as key, i (key)}
      {const Icon = $derived(icons[key])}
      <div
        class="field control"
        role="group"
        aria-label={controlNames[key]}
        draggable="true"
        ondragstart={() => (dragged = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={(e) => {
          e.preventDefault()
          move(dragged, i)
          dragged = -1
        }}
      >
        <span><Equal /><Icon />{controlNames[key]}</span>
        <div>
          <button
            class="icon"
            disabled={i === 0}
            aria-label={t('settings.appearance.controls.up', { name: controlNames[key] })}
            onclick={() => move(i, i - 1)}
          >
            <ChevronUp />
          </button><button
            class="icon"
            disabled={i === prefs.controls.length - 1}
            aria-label={t('settings.appearance.controls.down', { name: controlNames[key] })}
            onclick={() => move(i, i + 1)}
          >
            <ChevronDown />
          </button><button
            class="icon"
            aria-label={t('settings.appearance.controls.hide', { name: controlNames[key] })}
            onclick={() => prefs.controls.splice(i, 1)}
          >
            <X />
          </button>
        </div>
      </div>
    {:else}<p>{t('settings.appearance.controls.onlyBasic')}</p>{/each}
    <hr />
    <h3>{t('settings.appearance.controls.available')}</h3>
    {#each Object.keys(controlNames).filter((k) => !prefs.controls.includes(k)) as key}
      {const Icon = $derived(icons[key])}
      <div class="field control">
        <span><Icon />{controlNames[key]}</span><button
          class="btn"
          onclick={() => prefs.controls.push(key)}
        >
          <Plus />{t('settings.appearance.controls.add')}
        </button>
      </div>
    {:else}<p>{t('settings.appearance.controls.allVisible')}</p>{/each}
  </section>
  <section>
    <div class="field group">
      <h2>{t('settings.preview.title')}</h2>
      {skins[skin]}
    </div>
    <PlayerPreview {prefs} {skin} subtitles={false} />
    <div class="hint">
      <GripVertical />
      <p>{t('settings.appearance.controls.sortNote')}</p>
    </div>
  </section>
</div>
