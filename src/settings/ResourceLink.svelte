<script lang="ts">
  import { ExternalLink } from '@lucide/svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { version } from '../../package.json'
  import { native } from '../state/native'
  import { notices } from '../state/notices.svelte'

  const project = 'https://github.com/Saicooh/candyplay'
  const urls = {
    project,
    changelog: project + '/blob/main/CHANGELOG.md',
    release: project + '/releases/tag/v' + version,
    latest: project + '/releases/latest',
    issues: project + '/issues/new',
    steam: 'https://store.steampowered.com/app/993090/',
  }
  let {
    target,
    title,
    icon: Icon,
  }: { target: keyof typeof urls | 'licenses'; title: string; icon?: typeof ExternalLink } = $props()
  function open() {
    if (native) void invoke('open_resource', { target }).catch(notices.fail)
    else if (target !== 'licenses') window.open(urls[target], '_blank', 'noopener,noreferrer')
  }
</script>

{#if native || target !== 'licenses'}
  <button class={Icon ? 'box resource' : 'link'} onclick={open}>
    {#if Icon}<Icon />{/if}{title}<ExternalLink size={16} />
  </button>
{/if}

<style>
  .link {
    color: var(--accent);
    min-height: 2.7rem;
    gap: 0.55rem;
  }
  .link:hover {
    text-decoration: underline;
  }
</style>
