<script lang="ts">
  import { ChevronRight, FolderOpen, FolderPlus, Upload } from '@lucide/svelte'
  import { addFolder } from '../commands/folders.svelte'
  import { chooseFile, toggleExample } from '../commands/open'
  import { demoArt } from '../lib/example'
  import { t } from '../lib/i18n'
  import { preferences } from '../state/preferences.svelte'
</script>

<div class="welcome banner">
  <img class="feature welcome-art" alt="" src={preferences.light ? demoArt.day : demoArt.banner} />
  <div class="copy">
    <img class="mark" src="/candy.svg" alt="" />
    <h1>{t('welcome.title')}</h1>
    <div class="actions">
      <button class="btn primary" onclick={chooseFile}><FolderOpen />{t('actions.openFile')}</button
      ><button class="btn outline" onclick={addFolder}>
        <FolderPlus />{t('common.addFolder')}
      </button>
    </div>
    <p class="drop"><Upload size={18} />{t('welcome.drop')}</p>
    <button class="explore" onclick={toggleExample}>
      {t('welcome.example')}
      <ChevronRight size={16} />
    </button>
  </div>
</div>

<style>
  h1 {
    white-space: pre-line;
  }
</style>
