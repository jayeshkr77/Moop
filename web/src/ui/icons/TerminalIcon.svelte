<script lang="ts">
  const id = $props.id()
</script>

<linearGradient id="{id}-frame" x2="0" y2="1"><stop stop-color="#e9ecee" /><stop offset="1" stop-color="#a3abaf" /></linearGradient>
<linearGradient id="{id}-screen" x2="0" y2="1"><stop stop-color="#3b4145" /><stop offset="1" stop-color="#16191b" /></linearGradient>
<path fill="url(#{id}-frame)" d="M0 0h64v64H0z" />
<rect x="6" y="6" width="52" height="52" rx="13" fill="url(#{id}-screen)" />
<path fill="none" stroke="#fff" stroke-width="3.800" stroke-linecap="round" stroke-linejoin="round" d="m16.500 19 8.500 7.500-8.500 7.500" />
<path stroke="#7fe0a8" stroke-width="3.800" stroke-linecap="round" d="M29.500 35.500h11" />
