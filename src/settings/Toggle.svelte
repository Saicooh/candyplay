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
      | 'skipIntro'
      | 'spoilers'
      | 'fullscreen'
      | 'remember'
      | 'subtitleStyle'
      | 'announce'
    title: string
    note: string
  } = $props()
</script>

<label class="described">
  <span>{title}<small>{note}</small></span><input
    type="checkbox"
    role="switch"
    bind:checked={preferences.draft![name]}
  />
</label>
