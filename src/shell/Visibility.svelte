<script lang="ts">
  import { Eye, EyeOff } from '@lucide/svelte'
  import { t } from '../lib/i18n'
  import { menu } from '../state/dialogs.svelte'
  import { library } from '../state/library.svelte'
  import { notices } from '../state/notices.svelte'
  import { router } from '../state/router.svelte'

  let { title }: { title: string } = $props()
  let hidden = $derived(library.isHidden(title))

  function toggle(title: string) {
    const hide = !hidden
    menu.close()
    if (!library.setHidden(title, hide)) return
    if (hide) notices.show(t('library.seriesHidden', { title }))
    if (router.tab === 'hidden' ? !library.hidden.length : !library.filters.includes(router.tab))
      router.tab = 'all'
    if (router.page === 'series') void router.back()
  }
</script>

<button role="menuitem" onclick={() => toggle(title)}>
  {#if hidden}<Eye />{t('menus.restoreSeries')}{:else}<EyeOff />{t('menus.hideSeries')}{/if}
</button>
