<script lang="ts">
  import { labels, offsetOf, type Tag } from '../lib/episodeTags'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { correct, guide, guideId, overrides } from '../state/episodeTags.svelte'

  const m = dialogs.media!
  const id = guideId(m)
  const automatic = id && guide.cached(id, offsetOf(m.episode))?.[m.episode]
  let value = $state<Tag | 'auto'>(overrides(m)?.[m.episode] ?? 'auto')
  let error = $state('')
  function save() {
    try {
      correct(m, value === 'auto' ? undefined : value)
      dialogs.close()
    } catch {
      error = t('dialogs.episodeTag.error')
    }
  }
</script>

<p>{t('dialogs.episodeTag.note')}</p>
<select aria-label={t('dialogs.episodeTag.title')} bind:value>
  <option value="auto"
    >{t('dialogs.episodeTag.auto')}{automatic ? ' · ' + t(`episode.${automatic}`) : ''}</option
  >
  {#each labels as tag}
    <option value={tag}>{t(`episode.${tag}`)}</option>
  {/each}
</select>
{#if error}<p role="alert">{error}</p>{/if}
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" onclick={save}>{t('settings.footer.save')}</button>
</div>

<style>
  select {
    width: 100%;
  }
</style>
