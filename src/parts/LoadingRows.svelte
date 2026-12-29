<script lang="ts">
  let { rows = 3, columns = 1 }: { rows?: number; columns?: number } = $props()
</script>

<div class="skeleton lines" style:--columns={columns} aria-hidden="true">
  {#each Array(columns) as _}
    <div>
      {#each Array(rows) as _}
        <i></i>
      {/each}
    </div>
  {/each}
</div>

<style>
  .lines {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    gap: 2rem;
    margin: 0.8rem 0 1.4rem;
  }
  i {
    width: 78%;
    margin-block: 0.65rem;
  }
  i:nth-child(even) {
    width: 54%;
  }
  i:nth-child(3n) {
    width: 65%;
  }
</style>
