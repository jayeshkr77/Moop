<script lang="ts">
  import Wordmark from '../ui/Wordmark.svelte'

  let visible = $state(true)
</script>

{#if visible}
  <div class="opening" onanimationend={(e) => { if (e.target === e.currentTarget) visible = false }}>
    <Wordmark expanding />
  </div>
{/if}

<style>
  .opening {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    background: var(--desk);
    font-size: clamp(38px, 6vw, 92px);
    pointer-events: none;
    animation: leave 260ms ease-in 1450ms forwards;
  }
  @keyframes leave { to { opacity: 0; transform: scale(1.04); } }
  @media (prefers-reduced-motion: reduce) { .opening { animation-delay: 900ms; } }
</style>
