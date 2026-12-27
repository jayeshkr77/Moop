<script lang="ts">
  import type { Snapshot } from '../../api/monitor.ts'
  import Chart from './Chart.svelte'
  import Facts from './Facts.svelte'
  import { memory } from './format.ts'
  import type { Reading } from './history.svelte.ts'

  let { snapshot, readings }: { snapshot: Snapshot; readings: Reading[] } = $props()

  const now = $derived(snapshot.memory)
  const moop = $derived(snapshot.processes.reduce((sum, p) => sum + p.memory, 0))
</script>

<Chart label="Memory used" {readings} series={[{ name: 'Used', value: (r) => r.memoryUsed }]} max={now.total} format={memory} />

<Facts facts={[
  ['Used', memory(now.total - now.available)],
  ['Available', memory(now.available)],
  ['Total', memory(now.total)],
  ['Used by Moop', memory(moop)],
  ['Swap used', now.swap_total && `${memory(now.swap_total - now.swap_free)} of ${memory(now.swap_total)}`],
]} />
