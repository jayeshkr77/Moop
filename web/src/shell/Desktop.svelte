<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import { battery } from '../api/battery.svelte.ts'
  import { Connection, type ServerEvent } from '../api/connection.svelte.ts'
  import { placeList } from '../api/places.svelte.ts'
  import { getSession, type Session } from '../api/session.ts'
  import { setup, type Part } from '../api/setup.svelte.ts'
  import { droppedItems } from '../ui/dropped.ts'
  import AppDrawer from './AppDrawer.svelte'
  import Banner from './Banner.svelte'
  import Dock from './Dock.svelte'
  import { fullScreen } from './full-screen.svelte.ts'
  import { snapRect, type Snap } from './geometry.ts'
  import { browserLayout } from './layout-store.ts'
  import MenuBar from './MenuBar.svelte'
  import NotificationCenter from './NotificationCenter.svelte'
  import { notifications } from './notifications.svelte.ts'
  import { FIRST_APP, findApp } from './registry.ts'
  import Wallpaper from './Wallpaper.svelte'
  import Window from './Window.svelte'
  import { WindowManager } from './windows.svelte.ts'

  let { session, onrevoked }: { session: Session; onrevoked: () => void } = $props()

  const INSTALLED: Record<Part, [string, string]> = {
    tools: ['Developer tools are ready', 'Open VS Code, or a Terminal to use Python and Git.'],
    browser: ['Chromium is ready', 'Open Browser to use it.'],
  }
  const TOOLS_LATER = 'moop.tools-later'
  const manager = new WindowManager(browserLayout, (app) => findApp(app) !== undefined)
  const connection = new Connection(async () => (await getSession()) !== null, () => onrevoked(), receive)
  let area: HTMLElement
  let preview = $state<Snap | null>(null)
  let ready = $state(false)
  let centerOpen = $state(false)
  let drawerOpen = $state(false)
  /** The bars of a window that covers everything are showing, because the pointer is at the top. */
  let peek = $state(false)
  let enteredForWindow = false
  let toolsLater = $state(localStorage.getItem(TOOLS_LATER) !== null)
  let requests = $state.raw<Record<string, unknown>>({})

  const toolsState = $derived(setup.parts.tools?.state)
  const showTools = $derived(
    toolsState === 'running' || toolsState === 'failed' || (toolsState === 'missing' && !toolsLater),
  )
  const attention = $derived(notifications.unseen + Number(showTools) + Number(placeList.storageLocked))
  const covered = $derived(manager.windows.some((w) => !w.minimized && (w.snap === 'full' || w === manager.immersed)))

  onMount(() => {
    const restored = manager.restore({ w: area.clientWidth, h: area.clientHeight })
    if (!restored) launch(FIRST_APP)
    ready = true
    connection.open()
    refreshPlaces()
    const observer = new ResizeObserver(() => manager.setArea({ w: area.clientWidth, h: area.clientHeight }))
    observer.observe(area)
    return () => {
      observer.disconnect()
      connection.close()
    }
  })

  /** Access may have been allowed on the phone while this page was in the background. */
  const refreshPlaces = () => placeList.refresh().catch(() => {})

  function receive(event: ServerEvent) {
    if (event.type === 'battery') {
      battery.level = event
      return
    }
    const wasRunning = setup.parts[event.part]?.state === 'running'
    setup.parts[event.part] = event.status
    if (!wasRunning) return
    if (event.status.state === 'ready') notifications.notify(...INSTALLED[event.part])
    if (event.status.state === 'failed') notifications.notify("Setup didn't finish", event.status.message)
  }

  function launch(id: string, request?: unknown) {
    const app = findApp(id)
    if (!app) return
    // Replaced even when empty, so reopening an app doesn't repeat an old request.
    requests = { ...requests, [id]: request }
    drawerOpen = false
    manager.open(id, app.size)
  }

  /** Gives one window the computer's whole screen, or takes it back. */
  function toggleImmersed(app: string) {
    peek = false
    if (manager.immersed?.app === app) {
      manager.immerse(null)
      if (enteredForWindow) fullScreen.leave()
      return
    }
    manager.focus(app)
    manager.immerse(app)
    enteredForWindow = !fullScreen.on
    if (enteredForWindow) fullScreen.enter()
  }

  // Holding Escape leaves full screen without asking us.
  $effect(() => {
    if (!fullScreen.on) untrack(() => manager.immerse(null))
  })

  function onpointerover(event: PointerEvent) {
    if (peek && !(event.target as HTMLElement).closest('[data-bar], [popover]')) peek = false
  }

  function hideTools() {
    toolsLater = true
    localStorage.setItem(TOOLS_LATER, 'yes')
  }

  /** Ctrl+Alt+arrows: left and right halves, up to maximize, down to restore or minimize. Enter: full screen. */
  function onkeydown(event: KeyboardEvent) {
    const window = manager.active
    if (!window || !event.ctrlKey || !event.altKey) return
    if (event.key === 'Enter' || (event.key === 'ArrowDown' && manager.immersed)) toggleImmersed(window.app)
    else if (event.key === 'ArrowLeft') manager.snap(window.app, 'left')
    else if (event.key === 'ArrowRight') manager.snap(window.app, 'right')
    else if (event.key === 'ArrowUp') manager.snap(window.app, 'full')
    else if (event.key === 'ArrowDown') window.snap ? manager.snap(window.app, null) : manager.minimize(window.app)
    else return
    event.preventDefault()
  }

  const onDesktop = (event: DragEvent) =>
    event.dataTransfer!.types.includes('Files') && !(event.target as HTMLElement).closest('section')

  /** Without this, a file dropped in the wrong spot would replace the whole desktop. */
  function ondragover(event: DragEvent) {
    if (event.defaultPrevented) return
    event.preventDefault()
    event.dataTransfer!.dropEffect = onDesktop(event) ? 'copy' : 'none'
  }

  async function ondrop(event: DragEvent) {
    if (event.defaultPrevented) return
    event.preventDefault()
    if (onDesktop(event)) launch('files', { items: await droppedItems(event.dataTransfer!) })
  }

  const px = (snap: Snap) => {
    const r = snapRect(snap, manager.area)
    return `left:${r.x}px;top:${r.y}px;width:${r.w}px;height:${r.h}px`
  }
</script>

<svelte:window {onkeydown} {ondragover} {ondrop} onfocus={refreshPlaces} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={["desktop", { immersed: manager.immersed }]} {onpointerover}>
  <Wallpaper {covered} />
  <MenuBar
    appName={findApp(manager.active?.app ?? '')?.name ?? 'Desktop'}
    connection={connection.state}
    {attention}
    {centerOpen}
    floating={manager.immersed !== null}
    {peek}
    {launch}
    ontogglecenter={() => (centerOpen = !centerOpen)}
  />
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <main bind:this={area} onpointerdown={() => (centerOpen = false)}>
    {#if preview}<div class="preview" style={px(preview)}></div>{/if}
    {#if ready}
      {#each manager.windows as window (window.app)}
        <Window
          {window}
          {manager}
          app={findApp(window.app)!}
          props={{ session, active: manager.active === window, launch, close: () => manager.close(window.app), request: requests[window.app] }}
          {peek}
          onpreview={(snap) => (preview = snap)}
          onimmerse={() => toggleImmersed(window.app)}
        />
      {/each}
    {/if}
  </main>
  {#if manager.immersed}<div class={["top-edge", { peek }]} data-bar onpointerenter={() => (peek = true)}></div>{/if}
  {#if drawerOpen}<AppDrawer {launch} onclose={() => (drawerOpen = false)} />{/if}
  <Dock {manager} {launch} {drawerOpen} ontoggledrawer={() => (drawerOpen = !drawerOpen)} />
  {#if centerOpen}
    <NotificationCenter {showTools} storageLocked={placeList.storageLocked} ontoolslater={hideTools} onclose={() => (centerOpen = false)} />
  {:else}
    <Banner />
  {/if}
</div>

<style>
  .desktop { position: relative; height: 100%; display: grid; grid-template-rows: auto 1fr; overflow: hidden; }
  .top-edge { position: absolute; z-index: 4; inset: 0 0 auto; height: 4px; }
  /* Stands in for the bars while they slide in, or the pointer would be over the app and hide them again. */
  .top-edge.peek { animation: hold 220ms step-end; }
  @keyframes hold { from { height: 66px; } }
  .immersed { grid-template-rows: 1fr; }
  /* Its own layer, so windows never rise above the menu bar or dock. */
  main { position: relative; z-index: 0; overflow: hidden; min-height: 0; }
  .preview { position: absolute; border: 2px solid rgb(255 255 255 / 0.7); border-radius: var(--radius-window); background: rgb(255 255 255 / 0.22); }
</style>
