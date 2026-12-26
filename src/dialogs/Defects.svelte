<script lang="ts">
  import { Play, X } from '@lucide/svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { play } from '../commands/playback.svelte'
  import { clock } from '../lib/format'
  import { t } from '../lib/i18n'
  import type { Defect, Media } from '../lib/types'
  import { native } from '../state/native'
  import { notices } from '../state/notices.svelte'
  let { m }: { m: Media } = $props()
  let list = $state.raw<Defect[]>([])
  $effect(() => {
    if (native && m.id > 0) {
      invoke<Defect[]>('defects', { id: m.id })
        .then((found) => (list = found))
        .catch(notices.fail)
    }
  })
  async function forget(d: Defect) {
    await invoke('forget_defect', { id: d.id }).catch(notices.fail)
    list = list.filter((other) => other !== d)
  }
</script>

{#if list.length}
  <h3 class="caption">{t('dialogs.details.defects')}</h3>
  <ul class="list tight">
    {#each list as d (d.id)}
      <li>
        <b>{clock(d.at)}</b>
        <p class="grow">{d.profile}</p>
        <button
          class="icon"
          aria-label={t('dialogs.details.seeAt', { time: clock(d.at) })}
          title={t('dialogs.details.see')}
          onclick={() => play(m, { at: Math.max(0, d.at - 3) })}
        >
          <Play size={18} fill="currentColor" />
        </button>
        <button
          class="icon"
          aria-label={t('dialogs.details.forgetAt', { time: clock(d.at) })}
          title={t('dialogs.details.forget')}
          onclick={() => forget(d)}
        >
          <X />
        </button>
      </li>
    {/each}
  </ul>
{/if}
