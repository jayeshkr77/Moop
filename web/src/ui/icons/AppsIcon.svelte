<script lang="ts">
  const id = $props.id()
  const colors = ['#f2695c', '#f6a63c', '#f4d04a', '#58c06b', '#3aa6e8', '#5a72e0', '#a16bd8', '#e86fa3', '#8d979c']
</script>

<linearGradient id="{id}-tile" x2="0" y2="1"><stop stop-color="#fdfdfd" /><stop offset="1" stop-color="#cfd5d9" /></linearGradient>
<path fill="url(#{id}-tile)" d="M0 0h64v64H0z" />
{#each colors as color, i (color)}
  <rect x={12 + (i % 3) * 14.500} y={12 + Math.floor(i / 3) * 14.500} width="11" height="11" rx="3.200" fill={color} />
{/each}
