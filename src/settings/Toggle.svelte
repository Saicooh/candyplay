<script lang="ts">
  import { preferences } from '../state/preferences.svelte'
  let {
    name,
    title,
    note,
  }: {
    name:
      | 'resume'
      | 'autoNext'
      | 'skipExtras'
      | 'skipIntro'
      | 'autoSkipIntro'
      | 'autoSkipEnding'
      | 'spoilers'
      | 'discord'
      | 'discordHidePaused'
      | 'discordInvite'
      | 'discordThumbs'
      | 'discordUpload'
      | 'fullscreen'
      | 'remember'
      | 'subtitleStyle'
      | 'announce'
      | 'lossless'
      | 'night'
      | 'fps'
      | 'metadata'
      | 'manualSync'
      | 'episodeAlerts'
      | 'windowsAlerts'
      | 'episodeTags'
      | 'updates'
    title: string
    note?: string
  } = $props()
</script>

<label class="described">
  <span
    >{title}{#if note}<small>{note}</small>{/if}</span
  ><input type="checkbox" role="switch" bind:checked={preferences.draft![name]} />
</label>
