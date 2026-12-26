<script lang="ts">
  import { correct } from '../commands/episodes'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  const m = dialogs.media!
  const total = m.unsure ? 0 : library.totalOf(m.title, m.season)
  /** El número cuenta desde el principio de la serie, no de la temporada. */
  const beyond = total && m.episode > total ? m.episode - total : 0
  let title = $state(m.unsure ? '' : m.title)
  let season = $state(m.season)
  let episode = $state(m.episode)
  let following = $state(false)
  let moved = $derived(season !== m.season || episode !== m.episode)
  let later = $derived(
    library.ownerOf(m)?.items.filter((e) => e.season === m.season && e.episode > m.episode).length ?? 0,
  )
  function suggest() {
    season = m.season + 1
    episode = beyond
    following = true
  }
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    correct(m, title.trim(), season, episode, moved && following)
  }}
>
  <label>{t('fields.series')}<input required maxlength={120} bind:value={title} /></label>
  <label
    >{t('fields.season')}<input required type="number" min="0" max="999" bind:value={season} /></label
  >
  <label
    >{t('fields.episode')}<input
      required
      type="number"
      min="0"
      max="99999"
      bind:value={episode}
    /></label
  >
  {#if beyond && !moved}
    <p class="suggestion">
      {t('dialogs.edit.beyond', { season: m.season, n: total })}
      <button type="button" class="btn outline" onclick={suggest}>
        {t('dialogs.edit.use', { season: m.season + 1, episode: beyond })}
      </button>
    </p>
  {/if}
  {#if !m.unsure && moved}
    <label class="check">
      <input type="checkbox" class="tick" bind:checked={following} />
      <span>
        {t('dialogs.edit.following')}<small>
          {t(later ? 'dialogs.edit.moreAndLater' : 'dialogs.edit.later', { n: later })}
        </small>
      </span>
    </label>
  {/if}
  <p>{t('dialogs.edit.note')}</p>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" type="submit">{t('dialogs.saveChanges')}</button>
  </div>
</form>
