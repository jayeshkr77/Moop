<script lang="ts">
  import type { Snapshot } from '../../api/monitor.ts'
  import { formatSize } from '../files/paths.ts'
  import Chart from './Chart.svelte'
  import Facts from './Facts.svelte'
  import { niceCeiling, rate } from './format.ts'
  import type { Reading } from './history.svelte.ts'

  let { snapshot, readings }: { snapshot: Snapshot; readings: Reading[] } = $props()

  const now = $derived(readings.at(-1))
  const top = $derived(niceCeiling(Math.max(...readings.map((r) => Math.max(r.received, r.sent))), 10_000))
</script>

<Chart
  label="Network speed"
  {readings}
  series={[{ name: 'Receiving', value: (r) => r.received }, { name: 'Sending', value: (r) => r.sent }]}
  max={top}
  format={rate}
/>
<Facts facts={[
  ['Receiving', now && rate(now.received)],
  ['Sending', now && rate(now.sent)],
  ['Received since start-up', snapshot.device && formatSize(snapshot.device.received)],
  ['Sent since start-up', snapshot.device && formatSize(snapshot.device.sent)],
]} />
