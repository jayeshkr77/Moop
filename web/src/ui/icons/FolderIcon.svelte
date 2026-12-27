<script lang="ts">
  let { size }: { size: number } = $props()

  const id = $props.id()
</script>

<svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true">
  <linearGradient id={id} x2="0" y2="1"><stop stop-color="#79caff" /><stop offset="1" stop-color="#3b9cec" /></linearGradient>
  <path fill="#2b83d3" d="M1.500 6a2 2 0 0 1 2-2h5a2 2 0 0 1 1.400.600l1.100 1a2 2 0 0 0 1.400.600h8.100a2 2 0 0 1 2 2V12h-21z" />
  <rect x="1.500" y="8" width="21" height="12.500" rx="2" fill="url(#{id})" />
  <path stroke="#fff" stroke-opacity=".45" stroke-width=".600" d="M3.200 8.400h17.600" />
</svg>
