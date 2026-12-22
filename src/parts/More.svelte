<script lang="ts">
  /** Pide más filas cuando queda poco para llegar al final de una lista larga. */
  let { onmore }: { onmore: () => void } = $props()
  function watch(node: HTMLElement) {
    const near = new IntersectionObserver((e) => e.some((i) => i.isIntersecting) && onmore(), {
      root: node.closest('.episodes, main'),
      rootMargin: '1200px',
    })
    near.observe(node)
    return () => near.disconnect()
  }
</script>

<div class="more-rows" {@attach watch}></div>
