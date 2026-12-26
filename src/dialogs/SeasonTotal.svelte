<script lang="ts">
  import { change } from '../commands/episodes'
  import { seasonName } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { router } from '../state/router.svelte'
  const m = dialogs.media!
  // La temporada que se está viendo en la ficha, no la del episodio en curso.
  const season = router.selected ? router.season : m.season
  let total = $state(library.totalOf(m.title, season) || undefined)
</script>

<form
  onsubmit={(e) => {
    e.preventDefault()
    change(m.id, { action: 'total', season, total: total ?? 0 })
  }}
>
  <p>{m.title} · {seasonName(season)}</p>
  <label>
    {t('dialogs.seasonTotal.total')}<input
      type="number"
      min="0"
      max="9999"
      placeholder={t('dialogs.seasonTotal.optional')}
      bind:value={total}
    />
  </label>
  <div class="actions end">
    <button class="btn plain" type="button" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" type="submit">{t('common.save')}</button>
  </div>
</form>
