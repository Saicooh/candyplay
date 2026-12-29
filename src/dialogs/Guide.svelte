<script lang="ts">
  import { ArrowLeft, ArrowRight, Check, FolderPlus, Pause, Play } from '@lucide/svelte'
  import { MediaQuery } from 'svelte/reactivity'
  import { addFolder } from '../commands/folders.svelte'
  import { toggleExample } from '../commands/open'
  import { locale, t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { native } from '../state/native'
  import { router } from '../state/router.svelte'

  const steps = [
    ['folder', 'ep02', 'thumbnail'],
    ['resume', 'banner', 'backdrop'],
    ['explore', 'cover', 'poster'],
  ] as const
  const language = locale.startsWith('es') ? 'es' : 'en'
  const reduced = new MediaQuery('(prefers-reduced-motion: reduce)')
  let animate = $state<boolean>()
  let moving = $derived(animate ?? !reduced.current)
  let index = $state(0)
  let step = $derived(steps[index][0])
  let last = $derived(index === steps.length - 1)
  let start = $derived(router.page === 'home' && !library.db.items.length)

  function example() {
    dialogs.close()
    toggleExample()
  }
  function next() {
    if (!last) index++
    else if (!start) dialogs.close()
    else if (native) addFolder()
    else example()
  }
</script>

<div class="illustration">
  <div class="preview">
    <!-- Load every step at once so its clip and artwork change together. -->
    {#each steps as [name, art, place]}
      <div hidden={name !== step}>
        <img
          class="controls"
          width="1800"
          height="728"
          src={`/guide/${name}-${language}${moving ? '' : '-still'}.webp`}
          alt=""
        />
        <img
          class={['art', place]}
          src={`/art/azumanga-${art}-small.avif`}
          srcset={`/art/azumanga-${art}.avif 2x`}
          alt=""
        />
      </div>
    {/each}
  </div>
  <button
    class="icon"
    aria-label={t(moving ? 'guide.pause' : 'guide.play')}
    onclick={() => (animate = !moving)}
  >
    {#if moving}<Pause size={16} fill="currentColor" />{:else}<Play size={16} fill="currentColor" />{/if}
  </button>
</div>
<div class="progress">
  {#each steps as [name], i}
    <button
      aria-current={i === index ? 'step' : undefined}
      aria-label={t(`guide.${name}.title`)}
      onclick={() => (index = i)}
    ></button>
  {/each}
  <span>{t('guide.step', { current: index + 1, total: steps.length })}</span>
</div>
<div aria-live="polite" aria-atomic="true">
  <h2>{t(`guide.${step}.title`)}</h2>
  <p>{t(`guide.${step}.text`)}</p>
</div>
<!-- Change what each button says instead of replacing it, to keep the keyboard focus. -->
<div class="actions">
  <button onclick={() => (index ? index-- : dialogs.close())}>
    {#if index}<ArrowLeft size={18} />{t('guide.back')}{:else}{t('guide.skip')}{/if}
  </button>
  {#if last && start && native}
    <button class="btn outline" onclick={example}>{t('guide.example')}</button>
  {/if}
  <button class="btn primary" onclick={next}>
    {#if !last}{t('guide.next')}<ArrowRight size={18} />
    {:else if !start}<Check size={18} />{t('settings.footer.done')}
    {:else if native}<FolderPlus size={18} />{t('common.addFolder')}
    {:else}{t('guide.example')}{/if}
  </button>
</div>

<style>
  .illustration {
    position: relative;
    background: #191724;
    border-radius: 0.85rem;
    overflow: hidden;
  }
  .preview {
    --max-height: 40dvh;
    width: min(100%, calc(var(--max-height) * 900 / 364));
    margin-inline: auto;
    position: relative;
    isolation: isolate;
    background: linear-gradient(108deg, #191c2b, #392431);
  }
  .controls {
    width: 100%;
    height: auto;
    display: block;
  }
  /* Keep artwork at its native resolution, aligned with the 900 × 364 guide layout. */
  .art {
    position: absolute;
    object-fit: cover;
  }
  .thumbnail {
    left: calc(374 / 900 * 100%);
    top: calc(56 / 364 * 100%);
    width: calc(160 / 900 * 100%);
    aspect-ratio: 4 / 3;
    border-radius: 6% / 8%;
  }
  .poster {
    left: calc(115 / 900 * 100%);
    top: calc(33 / 364 * 100%);
    width: calc(206 / 900 * 100%);
    aspect-ratio: 206 / 298;
    border-radius: 6% / 4%;
  }
  .backdrop {
    inset: 0 0 0 auto;
    width: 70%;
    height: 100%;
    object-position: 50% 45%;
    mask-image: linear-gradient(90deg, transparent 5%, #0003 29%, #000 55%);
    z-index: -1;
  }
  .icon {
    position: absolute;
    right: 0.65rem;
    top: 0.65rem;
    color: white;
    background: #13121cb8;
    width: 2.2rem;
    height: 2.2rem;
    border-radius: 50%;
  }
  .icon:hover {
    background: #090814;
    color: white;
  }
  .progress {
    display: flex;
    align-items: center;
    color: var(--muted);
    font-size: 0.88rem;
    margin: 1.1rem 0 0.4rem;
  }
  .progress button {
    width: 1.95rem;
    height: 1.6rem;
  }
  .progress button:after {
    content: '';
    height: 0.28rem;
    width: 1.6rem;
    border-radius: 1rem;
    background: var(--line);
  }
  .progress button:hover:after {
    background: var(--muted);
  }
  .progress button[aria-current]:after {
    background: var(--accent);
  }
  .progress span {
    margin-left: 0.7rem;
  }
  h2 {
    font-size: 1.65rem;
  }
  p {
    margin: 0.5rem 0 1.4rem;
    line-height: 1.55;
    min-height: 4.65em;
  }
  .actions {
    flex-wrap: wrap;
  }
  .actions button:first-child {
    margin-right: auto;
    color: var(--secondary);
    min-height: 2.5rem;
  }
  .actions button:first-child:hover {
    color: var(--accent);
  }
  @media (max-height: 560px) {
    .preview {
      --max-height: 33dvh;
    }
    p {
      margin-bottom: 0.65rem;
    }
    .progress {
      margin-top: 0.35rem;
    }
  }
</style>
