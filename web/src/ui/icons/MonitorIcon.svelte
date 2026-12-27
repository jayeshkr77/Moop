<script lang="ts">
  const id = $props.id()
</script>

<linearGradient id="{id}-tile" x2="0" y2="1"><stop stop-color="#f7f9fa" /><stop offset="1" stop-color="#c3cbcf" /></linearGradient>
<linearGradient id="{id}-screen" x2="0" y2="1"><stop stop-color="#24333c" /><stop offset="1" stop-color="#0e171c" /></linearGradient>
<path fill="url(#{id}-tile)" d="M0 0h64v64H0z" />
<rect x="7" y="7" width="50" height="50" rx="12" fill="url(#{id}-screen)" />
<path stroke="#fff" stroke-opacity=".1" d="M7 23.500h50M7 32h50M7 40.500h50M19.500 7v50M32 7v50M44.500 7v50" />
<path fill="none" stroke="#5fe08f" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M11 34h9l4-10 7 21 6-16 3 5h13" />
