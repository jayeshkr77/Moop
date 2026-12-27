<script lang="ts">
  import type { Snapshot } from '../../api/monitor.ts'
  import Chart from './Chart.svelte'
  import Facts from './Facts.svelte'
  import { celsius, duration, niceCeiling, watts } from './format.ts'
  import { batteryPower, type Reading } from './history.svelte.ts'

  let { snapshot, readings }: { snapshot: Snapshot; readings: Reading[] } = $props()

  const battery = $derived(snapshot.device?.battery)
  const top = $derived(niceCeiling(Math.max(...readings.map((r) => Math.abs(r.power))), 5))
</script>

{#if battery}
  <h3>{battery.charging ? 'Power going into the battery' : 'Power drawn from the battery'}</h3>
  <Chart label="Battery power" {readings} series={[{ name: 'Power', value: (r) => Math.abs(r.power) }]} max={top} format={watts} />
  <Facts facts={[
    ['Status', battery.status],
    ['Plugged into', battery.source],
    ['Full in', battery.minutes_to_full && duration(battery.minutes_to_full * 60)],
    ['Power', watts(batteryPower(snapshot))],
    ['Current', `${battery.milliamps.toLocaleString()} mA`],
    ['Voltage', `${battery.volts.toFixed(2)} V`],
    ['Temperature', celsius(battery.celsius)],
    ['Health', battery.health],
    ['Charge now', battery.charge_mah && `${battery.charge_mah.toLocaleString()} mAh`],
    ['Capacity when new', battery.design_mah && `${battery.design_mah.toLocaleString()} mAh`],
    ['Type', battery.technology],
  ]} />
{:else}
  <p>Waiting for the phone to report its battery.</p>
{/if}
