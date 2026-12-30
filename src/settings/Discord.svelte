<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { t } from '../lib/i18n'
  import { native } from '../state/native'
  import { unfold } from '../parts/motion'
  import { preferences } from '../state/preferences.svelte'
  import DiscordPreview from './DiscordPreview.svelte'
  import Toggle from './Toggle.svelte'

  let checking = $state(false)
  let result = $state('')
  async function check() {
    checking = true
    try {
      const invites = await invoke<boolean>('check_discord')
      result = t(invites ? 'settings.playback.discordConnected' : 'settings.playback.discordLimited')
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
  <div class="dependent" transition:unfold>
    <label class="described">
      <span>
        {t('settings.playback.discordCatalog')}
      </span>
      <select
        aria-label={t('settings.playback.discordCatalog')}
        bind:value={preferences.draft.discordCatalog}
      >
        <option value="anilist">AniList</option>
        <option value="mal">MyAnimeList</option>
      </select>
    </label>
    <Toggle name="discordHidePaused" title={t('settings.playback.discordHidePaused')} />
    <Toggle
      name="discordThumbs"
      title={t('settings.playback.discordThumbs')}
      note={t('settings.playback.discordThumbsNote')}
    />
    {#if preferences.draft.discordThumbs}
      <div class="dependent" transition:unfold>
        <Toggle
          name="discordUpload"
          title={t('settings.playback.discordUpload')}
          note={t('settings.playback.discordUploadNote')}
        />
      </div>
    {/if}
    <Toggle
      name="discordInvite"
      title={t('settings.playback.discordInvite')}
      note={t('settings.playback.discordInviteNote')}
    />
    {#if native}
      <div class="line">
        <small role="status">
          {checking ? t('settings.playback.discordChecking') : result}
        </small>
        <button class="btn outline" onclick={check} disabled={checking}>
          {t('settings.playback.discordTest')}
        </button>
      </div>
    {/if}
  </div>
{/if}
{#if preferences.draft}
  <h3>{t('settings.preview.title')}</h3>
  <DiscordPreview prefs={preferences.draft} />
{/if}

<style>
  h3 {
    margin: 1.5rem 0 0.8rem;
  }
  .line {
    flex-wrap: wrap;
    gap: 0.65rem;
  }
  .line small {
    flex: 1 1 14rem;
  }
</style>
