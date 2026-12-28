<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { t } from '../lib/i18n'
  import { native } from '../state/native'
  import { preferences } from '../state/preferences.svelte'
  import Toggle from './Toggle.svelte'

  let checking = $state(false)
  let result = $state('')
  async function check() {
    checking = true
    try {
      await invoke('check_discord')
      result = t('settings.playback.discordConnected')
    } catch (e) {
      result = String(e)
    } finally {
      checking = false
    }
  }
</script>

<Toggle
  name="discord"
  title={t('settings.playback.discord')}
  note={t('settings.playback.discordNote')}
/>
{#if preferences.draft?.discord}
  <Toggle
    name="discordHidePaused"
    title={t('settings.playback.discordHidePaused')}
    note={t('settings.playback.discordHidePausedNote')}
  />
{/if}
{#if native && preferences.draft?.discord}
  <div class="line">
    <small role="status">
      {checking
        ? t('settings.playback.discordChecking')
        : result || t('settings.playback.discordTestNote')}
    </small>
    <button class="btn outline" onclick={check} disabled={checking}>
      {t('settings.playback.discordTest')}
    </button>
  </div>
{/if}

<style>
  .line {
    flex-wrap: wrap;
    gap: 0.65rem;
  }
  .line small {
    flex: 1 1 14rem;
  }
</style>
