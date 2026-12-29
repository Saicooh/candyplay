<script lang="ts">
  let { count, airing = false }: { count: number; airing?: boolean } = $props()
</script>

{#each Array(count) as _}
  <div class={['card skeleton', { airing }]} aria-hidden="true">
    <div class="poster"></div>
    <div class="info">
      <i></i>
      <i></i>
      {#if airing}<i></i><i></i>{/if}
    </div>
  </div>
{/each}

<style>
  .card {
    pointer-events: none;
  }
  .info {
    flex: 1;
  }
  .info i {
    width: 85%;
    height: 1rem;
    margin-block: 0.35rem 0.72rem;
  }
  .info i + i {
    height: 0.78rem;
    width: 55%;
  }
  .airing .info i:nth-child(2) {
    width: 74%;
  }
  .airing .info i:last-child {
    width: 32%;
    margin-bottom: 0;
  }
</style>
