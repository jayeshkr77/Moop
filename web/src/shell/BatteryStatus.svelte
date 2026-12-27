<script lang="ts">
  let { percent, charging, onclick }: { percent: number; charging: boolean; onclick: () => void } = $props()

  const LOW = 20
</script>

<button class="bare" aria-label="Phone battery {percent}%{charging ? ', charging' : ''}" title="Phone battery" {onclick}>
  <span>{percent}%</span>
  <svg viewBox="0 0 28 14" width="28" height="14" aria-hidden="true">
    <rect class="case" x=".5" y="1" width="23" height="12" rx="3.500" />
    <path class="tip" d="M25 5v4c1-.300 1.800-1 1.800-2S26 5.300 25 5Z" />
    <rect class={{ charge: true, charging, low: percent <= LOW && !charging }} x="2" y="2.500" width={Math.max(2, 20 * percent / 100)} height="9" rx="2.200" />
    {#if charging}<path class="bolt" d="M13.300 1.500 7.800 7.700h3.700l-1.200 4.800 5.600-6.300h-3.700Z" />{/if}
  </svg>
</button>

<style>
  button.bare { display: flex; align-items: center; gap: 6px; height: 24px; padding: 0 8px; border-radius: 5px; font-variant-numeric: tabular-nums; }
  button.bare:hover { background: var(--glass-hover); }
  .case { fill: none; stroke: currentColor; opacity: 0.45; }
  .tip { fill: currentColor; opacity: 0.5; }
  .charge { fill: currentColor; }
  .charging { fill: light-dark(#2f9e4f, #45c268); }
  .low { fill: light-dark(#d0392f, #f0685e); }
  .bolt { fill: currentColor; stroke: light-dark(#fff, #1a1d1e); stroke-width: 1.200; paint-order: stroke; }
</style>
