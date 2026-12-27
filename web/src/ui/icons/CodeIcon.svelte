<script lang="ts">
  const id = $props.id()
</script>

<linearGradient id="{id}-tile" x2="0" y2="1"><stop stop-color="#fdfdfd" /><stop offset="1" stop-color="#d3dbe2" /></linearGradient>
<linearGradient id="{id}-fold" x2="0" y2="1"><stop stop-color="#3bb0f5" /><stop offset="1" stop-color="#1583cf" /></linearGradient>
<path fill="url(#{id}-tile)" d="M0 0h64v64H0z" />
<!-- A folded ribbon: two arms crossing towards the spine on the right. -->
<path fill="#0f6bb0" d="m12.500 38.200 26-23.700 4.500 11-24.500 19Z" />
<path fill="#1a86d0" d="m12.500 25.800 26 23.700 4.500-11-24.500-19Z" />
<path fill="url(#{id}-fold)" d="M38.500 14.500c.8-1.300 2.500-1.800 4-1.100l7.600 3.700c1 .5 1.700 1.600 1.700 2.700v24.400c0 1.100-.7 2.200-1.700 2.700l-7.600 3.700c-1.500.7-3.200.2-4-1.100 1.500.8 3.300-.3 3.300-2V16.500c0-1.700-1.800-2.800-3.300-2Z" />
