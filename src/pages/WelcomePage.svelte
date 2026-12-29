<script lang="ts">
  import { ChevronRight, CirclePlay, FolderOpen, FolderPlus, Upload } from '@lucide/svelte'
  import { dialogs } from '../state/dialogs.svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { demoArt } from '../lib/example'
  import { fadeImage } from '../parts/fadeImage'
  import { t } from '../lib/i18n'
  import { preferences } from '../state/preferences.svelte'
  let src = $derived(preferences.light ? demoArt.day : demoArt.banner)
</script>

<div class="welcome banner">
  <img class="feature welcome-art" alt="" {src} {@attach fadeImage(src)} />
  <div class="copy">
    <img class="mark" src="/candy.svg" alt="" />
    <div class="intro">
      <h1>{t('welcome.title')}</h1>
      <p>{t('welcome.description')}</p>
    </div>
    <div class="actions">
      <button class="btn primary" onclick={chooseFile}><FolderOpen />{t('actions.openFile')}</button
      ><button class="btn outline" onclick={addFolder}>
        <FolderPlus />{t('common.addFolder')}
      </button>
    </div>
    <div class="drop">
      <Upload size={18} />{t('welcome.drop')}
      <button onclick={() => dialogs.show('guide')}><CirclePlay size={18} />{t('guide.open')}</button>
    </div>
    <div class="example">
      <button class="explore" onclick={toggleExample} aria-describedby="example-note">
        {t('welcome.example')}
        <ChevronRight size={16} />
      </button>
      <p id="example-note">{t('welcome.exampleNote')}</p>
    </div>
  </div>
</div>

<style>
  .drop {
    flex-wrap: wrap;
  }
  .drop button {
    color: var(--fg);
    gap: 0.45rem;
    margin-left: 0.55rem;
  }
  .drop button:hover {
    text-decoration: underline;
  }
  h1 {
    white-space: pre-line;
  }
  .intro p {
    max-width: min(24rem, 43vw);
    margin-top: 0.85rem;
    color: inherit;
    opacity: 0.86;
    font-size: 1.1rem;
    line-height: 1.5;
    text-wrap: pretty;
  }
  .example p {
    color: var(--secondary);
    font-size: 0.92rem;
  }
</style>
