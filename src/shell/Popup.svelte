<script lang="ts">
  import type { Snippet } from 'svelte'
  import { menu } from '../state/dialogs.svelte'
  let { title, children }: { title: string; children: Snippet } = $props()
</script>

<div
  class="popup menu"
  role="menu"
  aria-label={title}
  tabindex="-1"
  bind:clientHeight={menu.height}
  style:right={menu.right + 'px'}
  style:top={menu.top + 'px'}
  onkeydown={menu.keys}
>
  <p>{title}</p>
  {@render children()}
</div>
