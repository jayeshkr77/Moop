<script lang="ts">
  // Moop is "Mobile desktop" with the middle folded away.
  let { expanding = false }: { expanding?: boolean } = $props()

  function unfold(fold: HTMLElement) {
    if (!expanding) return
    const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches
    fold.animate([{ width: '0' }, { width: `${fold.scrollWidth}px` }], {
      delay: reduced ? 0 : 420,
      duration: reduced ? 1 : 620,
      easing: 'cubic-bezier(0.3, 0.9, 0.25, 1)',
      fill: 'forwards',
    })
  }
</script>

<span class="wordmark" role="img" aria-label={expanding ? 'Moop, mobile desktop' : 'Moop'}>
  <span>Mo</span><span class="fold" {@attach unfold}>bile deskt</span><span>op</span>
</span>

<style>
  .wordmark { display: inline-flex; font-weight: 600; letter-spacing: -0.03em; line-height: 1.2; white-space: pre; }
  .fold { width: 0; overflow: hidden; color: var(--muted); }
</style>
