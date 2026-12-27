<script lang="ts">
  import type { Component } from 'svelte'

  /** `icon` is SVG shapes that fill a 64 by 64 tile. */
  let { icon: Icon, size }: { icon: Component; size: number } = $props()

  const id = $props.id()
  const TILE = 'M20 2h24c12.5 0 18 5.5 18 18v24c0 12.5-5.5 18-18 18H20C7.5 62 2 56.5 2 44V20C2 7.5 7.5 2 20 2Z'
</script>

<!-- Every app draws on the same 64 by 64 tile. Its corners and edge light are added here. -->
<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <clipPath id="{id}-tile"><path d={TILE} /></clipPath>
  <linearGradient id="{id}-edge" x2="0" y2="1">
    <stop stop-color="#fff" stop-opacity=".6" /><stop offset=".3" stop-color="#fff" stop-opacity=".08" />
    <stop offset="1" stop-color="#000" stop-opacity=".16" />
  </linearGradient>
  <g clip-path="url(#{id}-tile)"><Icon /></g>
  <path d={TILE} fill="none" stroke="url(#{id}-edge)" />
</svg>

<style>
  svg { display: block; filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.3)); }
</style>
