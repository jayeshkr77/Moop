<script lang="ts">
  const id = $props.id()
  const spokes = [0, 120, 240]
</script>

<linearGradient id="{id}-tile" x2="0" y2="1"><stop stop-color="#b9c0c4" /><stop offset="1" stop-color="#697176" /></linearGradient>
<linearGradient id="{id}-metal" x1="0" y1="10" x2="0" y2="54" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" /><stop offset="1" stop-color="#cdd3d6" /></linearGradient>
<path fill="url(#{id}-tile)" d="M0 0h64v64H0z" />
<circle cx="32" cy="32" r="21" fill="#3c4347" />
<g fill="none" stroke="url(#{id}-metal)">
  <!-- 24 teeth: 48 equal dashes around a circle of radius 19.5. -->
  <circle cx="32" cy="32" r="19.500" stroke-width="3.600" stroke-dasharray="2.5525" />
  <circle cx="32" cy="32" r="16" stroke-width="4" />
  <circle cx="32" cy="32" r="4.500" stroke-width="3.500" />
</g>
<g fill="url(#{id}-metal)">
  {#each spokes as turn (turn)}<rect x="30.300" y="16" width="3.400" height="12" transform="rotate({turn} 32 32)" />{/each}
</g>
