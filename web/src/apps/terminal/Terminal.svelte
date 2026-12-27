<script lang="ts">
  import { Plus, X } from '@lucide/svelte'
  import { closeTerminal, listTerminals, openTerminal, type NewTerminal, type TerminalInfo } from '../../api/terminals.ts'
  import type { AppProps } from '../../shell/registry.ts'
  import Pane from './Pane.svelte'
  import { lastSize } from './size.ts'

  let { request, active }: AppProps = $props()

  let tabs = $state.raw<TerminalInfo[]>([])
  let current = $state<number | null>(null)
  let titles = $state<Record<number, string>>({})
  let problem = $state('')
  /** Requests wait until the shells that are already running have been listed. */
  let ready = $state(false)

  start()

  async function start() {
    try {
      tabs = await listTerminals()
      current = tabs.at(-1)?.id ?? null
      if (tabs.length === 0 && request === undefined) await open({})
    } catch (e) {
      problem = (e as Error).message
    }
    ready = true
  }

  $effect(() => {
    if (ready && request) open(request as NewTerminal)
  })

  async function open(options: NewTerminal) {
    problem = ''
    try {
      const tab = await openTerminal({ size: lastSize(), ...options })
      tabs = [...tabs, tab]
      current = tab.id
    } catch (e) {
      problem = (e as Error).message
    }
  }

  function drop(id: number) {
    const index = tabs.findIndex((t) => t.id === id)
    tabs = tabs.filter((t) => t.id !== id)
    if (current === id) current = (tabs[index] ?? tabs.at(-1))?.id ?? null
  }

  const folder = (tab: TerminalInfo) => titles[tab.id] ?? tab.folder
  const title = (tab: TerminalInfo) => (folder(tab) === '~' ? 'Home' : folder(tab).split('/').pop() || '/')
</script>

<div class="terminal">
  <!-- Keeps the keyboard in the shell when a tab is clicked. -->
  <header role="presentation" onmousedown={(e) => e.preventDefault()}>
    <div class="tabs" role="tablist">
      {#each tabs as tab (tab.id)}
        <div class={['tab', { current: tab.id === current }]}>
          <button class="bare" role="tab" aria-selected={tab.id === current} title={folder(tab)} onclick={() => (current = tab.id)}>{title(tab)}</button>
          <button class="bare close" aria-label="Close {title(tab)}" onclick={() => closeTerminal(tab.id).catch(() => {}).then(() => drop(tab.id))}><X size={14} /></button>
        </div>
      {/each}
    </div>
    <button class="bare new" aria-label="New terminal" title="New terminal" onclick={() => open({})}><Plus size={17} /></button>
  </header>
  <div class="panes">
    {#each tabs as tab (tab.id)}
      <Pane id={tab.id} visible={tab.id === current} {active} onexit={() => drop(tab.id)} ontitle={(text) => (titles[tab.id] = text)} />
    {/each}
    {#if problem}<p role="alert">{problem}</p>
    {:else if ready && tabs.length === 0}<p><button onclick={() => open({})}>New terminal</button></p>{/if}
  </div>
</div>

<style>
  .terminal { height: 100%; display: grid; grid-template-rows: auto 1fr; }
  header { display: flex; align-items: center; border-bottom: 1px solid var(--line); }
  .tabs { display: flex; min-width: 0; overflow: hidden; }
  .tab { display: flex; align-items: center; min-width: 0; border-right: 1px solid var(--line); color: var(--muted); }
  .tab.current { background: var(--page); color: var(--text); }
  .tab [role='tab'] { display: block; padding: 6px 4px 6px 12px; max-width: 180px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tab [role='tab']:hover { background: none; }
  .close { width: 22px; height: 22px; margin-right: 5px; }
  .new { width: 32px; height: 28px; margin: 0 3px; flex: none; }
  .panes { background: var(--page); position: relative; min-height: 0; }
  p { position: absolute; top: 8px; margin: 0; padding: 10px 14px; }
</style>
