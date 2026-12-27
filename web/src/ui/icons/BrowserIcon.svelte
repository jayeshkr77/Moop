<script lang="ts">
  const id = $props.id()
</script>

<linearGradient id="{id}-tile" x2="0" y2="1"><stop stop-color="#fff" /><stop offset="1" stop-color="#dfe5e8" /></linearGradient>
<radialGradient id="{id}-globe" cx=".35" cy=".25" r=".9"><stop stop-color="#6fe0d2" /><stop offset=".5" stop-color="#1f9fd0" /><stop offset="1" stop-color="#1b4fb0" /></radialGradient>
<path fill="url(#{id}-tile)" d="M0 0h64v64H0z" />
<circle cx="32" cy="33.200" r="21" fill="#0a2b55" fill-opacity=".18" />
<circle cx="32" cy="32" r="21" fill="url(#{id}-globe)" />
<g fill="none" stroke="#fff" stroke-opacity=".85" stroke-width="2">
  <ellipse cx="32" cy="32" rx="9.500" ry="20" />
  <path d="M12 32h40M14.800 21.500h34.400M14.800 42.500h34.400" />
</g>
