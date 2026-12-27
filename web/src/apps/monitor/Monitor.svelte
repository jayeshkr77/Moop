<script lang="ts">
  import { BatteryMedium, Cpu, HardDrive, ListTree, MemoryStick, Wifi } from '@lucide/svelte'
  import type { Component } from 'svelte'
  import { watchPhone, type Snapshot } from '../../api/monitor.ts'
  import type { AppProps } from '../../shell/registry.ts'
  import { formatSize } from '../files/paths.ts'
  import Battery from './Battery.svelte'
  import { memory, percent, rate } from './format.ts'
  import { History, processorUse, type Reading } from './history.svelte.ts'
  import Memory from './Memory.svelte'
  import Network from './Network.svelte'
  import Processes from './Processes.svelte'
  import Processor from './Processor.svelte'
  import Storage from './Storage.svelte'

  interface Page {
    id: string
    name: string
    Icon: typeof Cpu
    Content: Component<{ snapshot: Snapshot; readings: Reading[] }>
    /** The one number worth seeing without opening the page. */
    headline: (snapshot: Snapshot) => string
  }

  let { request }: AppProps = $props()

  let snapshot = $state.raw<Snapshot | null>(null)
  const history = new History()

  $effect(() => watchPhone((next) => {
    snapshot = next
    history.add(next, performance.now())
  }))

  const pages: Page[] = [
    { id: 'processor', name: 'Processor', Icon: Cpu, Content: Processor, headline: (s) => percent(processorUse(s)) },
    { id: 'memory', name: 'Memory', Icon: MemoryStick, Content: Memory, headline: (s) => memory(s.memory.total - s.memory.available) },
    { id: 'battery', name: 'Battery', Icon: BatteryMedium, Content: Battery, headline: (s) => (s.device ? `${s.device.battery.percent}%` : '') },
    { id: 'network', name: 'Network', Icon: Wifi, Content: Network, headline: () => rate(history.readings.at(-1)?.received ?? 0) },
    { id: 'storage', name: 'Storage', Icon: HardDrive, Content: Storage, headline: (s) => `${formatSize(s.storage.free)} free` },
    { id: 'processes', name: 'Processes', Icon: ListTree, Content: Processes, headline: (s) => `${s.processes.length}` },
  ]
  let current = $state('processor')
  const page = $derived(pages.find((p) => p.id === current)!)

  $effect(() => {
    if (request) current = (request as { page: string }).page
  })
</script>

<div class="split">
  <nav class="sidebar" aria-label="Readings">
    {#each pages as { id, name, Icon, headline } (id)}
      <button class={['bare', { here: id === current }]} aria-current={id === current ? 'page' : undefined} onclick={() => (current = id)}>
        <Icon size={18} strokeWidth={1.7} />
        <span>{name}<small>{snapshot ? headline(snapshot) : ''}</small></span>
      </button>
    {/each}
  </nav>
  <div class="page">
    {#if snapshot}
      <header><h2>{page.name}</h2><strong>{page.headline(snapshot)}</strong></header>
      <page.Content {snapshot} readings={history.readings} />
      {#if snapshot.device}<footer>{snapshot.device.model}, Android {snapshot.device.android}</footer>{/if}
    {:else}
      <p>Taking the first readings</p>
    {/if}
  </div>
</div>

<style>
  .sidebar span { display: grid; line-height: 1.3; }
  small { min-height: 1.3em; color: var(--muted); font-size: 12px; font-weight: 400; font-variant-numeric: tabular-nums; }
  .page { display: grid; grid-template-columns: minmax(0, 1fr); align-content: start; gap: 14px; }
  header { display: flex; align-items: baseline; justify-content: space-between; }
  h2 { margin: 0; font-size: 20px; font-weight: 600; }
  strong { font-size: 26px; font-weight: 600; font-variant-numeric: tabular-nums; }
  footer, .page > p { color: var(--muted); margin: 0; }
  .page :global(h3) { margin: 0 0 -10px; font-size: inherit; font-weight: 600; }
  .page :global(p) { margin: 0; }
  .page :global(.muted) { color: var(--muted); }
  .page :global(table) { width: 100%; border-collapse: collapse; }
  .page :global(th) { font-weight: 400; color: var(--muted); text-align: right; padding: 0 0 5px 16px; white-space: nowrap; }
  .page :global(td) { padding: 0 0 0 16px; border-top: 1px solid color-mix(in srgb, var(--line) 55%, transparent); height: 29px; }
  .page :global(:is(th, td):first-child) { padding-left: 0; text-align: left; }
  .page :global(.wide) { width: 60%; text-align: left; }
  .page :global(.number) { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
