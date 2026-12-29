<script lang="ts">
  import { CheckCircle2, ChevronRight, File, FolderOpen, FolderSearch } from '@lucide/svelte'
  import { identify, relink } from '../commands/episodes'
  import { basename, clock, dirname } from '../lib/format'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  let m = $derived(dialogs.media!)
  let candidate = $derived(
    library.db.items.find(
      (u) => u.unsure && !library.unavailable(u) && u.season === m.season && u.episode === m.episode,
    ),
  )
</script>

{#if candidate}
  <b class="caption">{t('dialogs.locate.found')}</b>
  <div class="candidate">
    <File />
    <div class="grow">
      <h3>{basename(candidate.path)}</h3>
      <p>{dirname(candidate.path)}</p>
    </div>
    {#if candidate.duration}<small>{clock(candidate.duration)}</small>{/if}
    <CheckCircle2 />
  </div>
  <button class="explore" onclick={() => relink(m)}>
    <FolderOpen />{t('dialogs.locate.chooseAnother')}
  </button>
  <div class="actions end">
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" onclick={() => identify(candidate, m)}>
      <ChevronRight />{t('dialogs.locate.review')}
    </button>
  </div>
{:else}
  <p>{t('dialogs.locate.text')}</p>
  <p>{m.path}</p>
  <div class="actions end">
    <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
    <button class="btn primary" onclick={() => relink(m)}>
      <FolderSearch />{t('dialogs.locate.choose')}
    </button>
  </div>
{/if}
