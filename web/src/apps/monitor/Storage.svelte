<script lang="ts">
  import type { Snapshot } from '../../api/monitor.ts'
  import { formatSize } from '../files/paths.ts'
  import Facts from './Facts.svelte'
  import Meter from './Meter.svelte'

  let { snapshot }: { snapshot: Snapshot } = $props()

  const total = $derived(snapshot.storage.total)
  const free = $derived(snapshot.storage.free)
</script>

<Meter share={(total - free) / (total || 1)} label="Storage used" />
<Facts facts={[['Used', formatSize(total - free)], ['Free', formatSize(free)], ['Total', formatSize(total)]]} />
