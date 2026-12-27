<script lang="ts">
  const id = $props.id()
</script>

<linearGradient id="{id}-sky" x2="0" y2="1"><stop stop-color="#7ccbff" /><stop offset="1" stop-color="#1673e6" /></linearGradient>
<linearGradient id="{id}-front" x2="0" y2="1"><stop stop-color="#fff" /><stop offset="1" stop-color="#d3e8fd" /></linearGradient>
<path fill="url(#{id}-sky)" d="M0 0h64v64H0z" />
<path fill="#0b4fa8" fill-opacity=".55" d="M12 20.500a4 4 0 0 1 4-4h9.500a4 4 0 0 1 2.800 1.200l2.500 2.500a4 4 0 0 0 2.800 1.200H48a4 4 0 0 1 4 4V40H12z" />
<rect x="16" y="22.500" width="32" height="14" rx="1.500" fill="#fff" fill-opacity=".8" />
<path fill="#062f69" fill-opacity=".28" d="M11 28.500h42V45a4 4 0 0 1-4 4H15a4 4 0 0 1-4-4z" />
<rect x="11" y="27" width="42" height="21" rx="4" fill="url(#{id}-front)" />
