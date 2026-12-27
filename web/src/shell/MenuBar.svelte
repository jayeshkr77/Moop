<script lang="ts">
  import { Bell, Maximize, Minimize } from '@lucide/svelte'
  import { battery } from '../api/battery.svelte.ts'
  import type { ConnectionState } from '../api/connection.svelte.ts'
  import Clock from '../ui/Clock.svelte'
  import Menu, { type MenuItem } from '../ui/Menu.svelte'
  import Wordmark from '../ui/Wordmark.svelte'
  import BatteryStatus from './BatteryStatus.svelte'
  import { fullScreen } from './full-screen.svelte.ts'
  import { theme } from './theme.svelte.ts'

  let { appName, connection, attention, centerOpen, floating, peek, launch, ontogglecenter }: {
    appName: string
    connection: ConnectionState
    /** How many notifications are waiting. */
    attention: number
    centerOpen: boolean
    /** Hidden above the top edge, because a window covers the whole screen. */
    floating: boolean
    /** Shown even so. */
    peek: boolean
    launch: (app: string, request?: unknown) => void
    ontogglecenter: () => void
  } = $props()

  let menu = $state.raw<{ x: number; y: number; items: MenuItem[] } | null>(null)

  function openMenu(event: MouseEvent) {
    const { left, bottom } = (event.currentTarget as HTMLElement).getBoundingClientRect()
    const dark = theme.isDark()
    const items: MenuItem[] = [
      { label: 'Settings', action: () => launch('settings') },
      { label: dark ? 'Use light mode' : 'Use dark mode', action: () => theme.set(dark ? 'light' : 'dark') },
      { label: fullScreen.on ? 'Leave full screen' : 'Full screen', action: () => fullScreen.toggle(), separated: true },
    ]
    menu = { x: left, y: bottom + 4, items }
  }
</script>

<header data-bar class={{ floating, peek }}>
  <button class="bare moop" aria-label="Moop menu" aria-haspopup="menu" onclick={openMenu}><Wordmark /></button>
  <strong>{appName}</strong>
  <span class="status" role="status">{connection === 'offline' ? 'Reconnecting to the phone' : ''}</span>
  {#if battery.level}<BatteryStatus {...battery.level} onclick={() => launch('monitor', { page: 'battery' })} />{/if}
  <button
    class="bare"
    aria-label={fullScreen.on ? 'Leave full screen' : 'Full screen'}
    title={fullScreen.on ? 'Leave full screen' : 'Full screen'}
    onclick={() => fullScreen.toggle()}
  >{#if fullScreen.on}<Minimize size={15} />{:else}<Maximize size={15} />{/if}</button>
  <button
    class={['bare', 'center', { open: centerOpen }]}
    aria-label={attention ? `Notifications, ${attention} waiting` : 'Notifications'}
    aria-expanded={centerOpen}
    onclick={ontogglecenter}
  >
    <span class="bell"><Bell size={16} fill="currentColor" />{#if attention}<i></i>{/if}</span>
    <Clock />
  </button>
</header>

{#if menu}<Menu {...menu} onclose={() => (menu = null)} />{/if}

<style>
  header { position: relative; z-index: 2; display: flex; align-items: center; gap: 4px; height: var(--menubar); padding: 0 6px; background: var(--glass); backdrop-filter: blur(28px) saturate(1.8); border-bottom: 1px solid var(--glass-line); user-select: none; }
  .floating { position: absolute; inset: 0 0 auto; transform: translateY(-101%); transition: transform 160ms ease-out; }
  .floating.peek { transform: none; }
  button.bare { height: 24px; padding: 0 9px; display: flex; align-items: center; gap: 9px; border-radius: 5px; }
  button.bare:hover, .open { background: var(--glass-hover); }
  .moop { font-size: 16px; }
  strong { padding: 0 8px; font-weight: 600; }
  .status { flex: 1; text-align: right; padding-right: 8px; color: var(--danger); }
  /* Lowered to line up with the middle of the capitals, which sit below the middle of the line. */
  .bell { position: relative; top: 1.5px; display: grid; }
  i { position: absolute; top: -2px; right: -3px; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); border: 1.5px solid var(--surface); }
</style>
