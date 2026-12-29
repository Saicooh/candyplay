<script lang="ts">
  import { watchThrough } from '../commands/episodes'
  import { locale, t } from '../lib/i18n'
  import { unwatched } from '../lib/series'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { lists } from '../state/tracking.svelte'
  const m = dialogs.media!
  const count = unwatched(library.ownerOf(m)?.items ?? [m], m).length
  // Specials have no place in the season count of either service.
  let connected = $derived(m.season ? lists.filter((l) => l.accountId) : [])
  let send = $state(true)
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    watchThrough(m, send ? connected.map((l) => l.provider) : [])
  }}
>
  <p>{t('dialogs.watched.count', { n: count, episode: m.episode })}</p>
  {#if connected.length}
    <label class="check">
      <input type="checkbox" class="tick" bind:checked={send} />
      <span>
        {t('dialogs.watched.lists', {
          services: new Intl.ListFormat(locale).format(connected.map((l) => l.name)),
        })}<small>{t('dialogs.watched.note', { episode: m.episode })}</small>
      </span>
    </label>
  {/if}
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" type="submit">{t('dialogs.watched.title')}</button>
  </div>
</form>
