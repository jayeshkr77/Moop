<script lang="ts">
  import type { Snapshot } from '../../api/monitor.ts'
  import Chart from './Chart.svelte'
  import Facts from './Facts.svelte'
  import { celsius, duration, gigahertz, percent } from './format.ts'
  import type { Reading } from './history.svelte.ts'
  import Meter from './Meter.svelte'

  let { snapshot, readings }: { snapshot: Snapshot; readings: Reading[] } = $props()
</script>

<Chart label="Processor use" {readings} series={[{ name: 'Use', value: (r) => r.processor }]} max={1} format={percent} />

<table>
  <thead><tr><th>Core</th><th class="wide">Use</th><th></th><th>Clock speed</th><th>Top speed</th></tr></thead>
  <tbody>
    {#each snapshot.cores as core, i (i)}
      <tr>
        <td>{i + 1}</td>
        <td class="wide"><Meter share={core.usage} label="Core {i + 1}" /></td>
        <td class="number">{percent(core.usage)}</td>
        <td class="number">{gigahertz(core.mhz)}</td>
        <td class="number muted">{gigahertz(core.max_mhz)}</td>
      </tr>
    {/each}
  </tbody>
</table>

<Facts facts={[
  ['Temperature', celsius(snapshot.cpu_celsius)],
  ['Chip', snapshot.device?.chip],
  ['Phone on for', snapshot.device && duration(snapshot.device.uptime_seconds)],
]} />
