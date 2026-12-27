<script lang="ts">
  import { endProcess, type Process, type Snapshot } from '../../api/monitor.ts'
  import Confirm from '../../ui/Confirm.svelte'
  import { memory, percent } from './format.ts'

  let { snapshot }: { snapshot: Snapshot } = $props()

  type Key = 'name' | 'cpu' | 'memory'
  let key = $state<Key>('memory')
  let ending = $state.raw<Process | null>(null)
  let problem = $state('')

  const compare: Record<Key, (a: Process, b: Process) => number> = {
    name: (a, b) => a.name.localeCompare(b.name) || a.pid - b.pid,
    cpu: (a, b) => b.cpu - a.cpu || b.memory - a.memory,
    memory: (a, b) => b.memory - a.memory,
  }
  const sorted = $derived(snapshot.processes.toSorted(compare[key]))
  const columns: [Key, string][] = [['name', 'Name'], ['cpu', 'Processor'], ['memory', 'Memory']]

  async function end(process: Process) {
    problem = ''
    await endProcess(process.pid).catch((e: Error) => (problem = e.message))
  }
</script>

{#if problem}<p role="alert">{problem}</p>{/if}
<table>
  <thead>
    <tr>
      {#each columns as [id, label] (id)}
        <th class={{ wide: id === 'name' }} aria-sort={key === id ? (id === 'name' ? 'ascending' : 'descending') : 'none'}>
          <button class={['bare', { sorted: key === id }]} onclick={() => (key = id)}>{label}</button>
        </th>
      {/each}
      <th></th>
    </tr>
  </thead>
  <tbody>
    {#each sorted as process (process.pid)}
      <tr>
        <td class="wide name" title={process.command}>{process.name}</td>
        <td class="number">{percent(process.cpu)}</td>
        <td class="number">{memory(process.memory)}</td>
        <td class="number">{#if process.can_end}<button aria-label="End {process.name}" onclick={() => (ending = process)}>End</button>{/if}</td>
      </tr>
    {/each}
  </tbody>
</table>
<p class="muted">100% is one core fully used. Android hides other apps' processes, so this lists only Moop and what you run in it.</p>

{#if ending}
  <Confirm message={`End "${ending.name}"? Anything it hasn't saved is lost.`} action="End" onconfirm={() => ending && end(ending)} onclose={() => (ending = null)} />
{/if}

<style>
  .name { max-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  th button { font-weight: inherit; }
  .sorted { color: var(--text); font-weight: 600; }
  td button { padding: 0 9px; font-size: 13px; }
</style>
