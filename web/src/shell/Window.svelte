<script lang="ts">
  import { Maximize2, Minimize2, Minus, X } from '@lucide/svelte'
  import { untrack } from 'svelte'
  import { resize, snapAt, type Edge, type Rect, type Snap } from './geometry.ts'
  import type { AppDefinition, AppProps } from './registry.ts'
  import type { AppWindow, WindowManager } from './windows.svelte.ts'

  let { window, manager, app, props, peek, onpreview, onimmerse }: {
    window: AppWindow
    manager: WindowManager
    app: AppDefinition
    props: AppProps
    /** Show the title bar of a window that covers the whole screen. */
    peek: boolean
    onpreview: (snap: Snap | null) => void
    onimmerse: () => void
  } = $props()

  const EDGES: Edge[] = ['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw']
  const DRAG_THRESHOLD = 4
  const frame = $derived(manager.frame(window))
  const immersed = $derived(manager.immersed === window)
  const active = $derived(manager.active === window)
  // An app is loaded once per window, so later changes to the prop don't matter.
  let section: HTMLElement
  let content = $state(untrack(() => app.load()))

  /** Follows a pointer until it is released, reporting distance from where it started. */
  function track(event: PointerEvent, move: (dx: number, dy: number, e: PointerEvent) => void, end: () => void) {
    if (event.button !== 0) return
    const target = event.currentTarget as HTMLElement
    target.setPointerCapture(event.pointerId)
    const onmove = (e: PointerEvent) => move(e.clientX - event.clientX, e.clientY - event.clientY, e)
    const stop = () => {
      target.removeEventListener('pointermove', onmove)
      target.removeEventListener('pointerup', stop)
      target.removeEventListener('pointercancel', stop)
      end()
    }
    target.addEventListener('pointermove', onmove)
    target.addEventListener('pointerup', stop)
    target.addEventListener('pointercancel', stop)
  }

  function startDrag(event: PointerEvent) {
    if (immersed || (event.target as HTMLElement).closest('button')) return
    const from = frame
    const origin = section.offsetParent!.getBoundingClientRect()
    const pointerX = event.clientX - origin.x
    // Dragging a snapped window restores its size, keeping the pointer over the title bar.
    const grip = (pointerX - from.x) / from.w
    let start: Rect | null = null
    let zone: Snap | null = null
    track(event, (dx, dy, e) => {
      if (!start) {
        if (Math.hypot(dx, dy) < DRAG_THRESHOLD) return
        const { w, h } = window.rect
        start = window.snap ? { x: pointerX - w * grip, y: from.y, w, h } : from
      }
      manager.place(window.app, { ...start, x: start.x + dx, y: start.y + dy })
      zone = snapAt(e.clientX - origin.x, e.clientY - origin.y, manager.area)
      onpreview(zone)
    }, () => {
      onpreview(null)
      if (!start) return
      manager.settle(window.app)
      if (zone) manager.snap(window.app, zone)
    })
  }

  function startResize(event: PointerEvent, edge: Edge) {
    const start = frame
    track(event, (dx, dy) => manager.place(window.app, resize(start, edge, dx, dy)), () => manager.settle(window.app))
  }
</script>

<!-- Clicks inside a frame, such as a PDF, are only noticed as the page losing focus. -->
<svelte:window onblur={() => {
  if (document.activeElement instanceof HTMLIFrameElement && section.contains(document.activeElement)) manager.focus(window.app)
}} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  bind:this={section}
  class={{ active, snapped: window.snap || immersed, immersed, peek }}
  hidden={window.minimized}
  aria-label={app.name}
  style="transform:translate({frame.x}px,{frame.y}px);width:{frame.w}px;height:{frame.h}px;z-index:{window.z}"
  onpointerdowncapture={() => manager.focus(window.app)}
  onfocusin={() => manager.focus(window.app)}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header
    data-bar
    onpointerdown={startDrag}
    onmousedown={(e) => e.preventDefault()}
    ondblclick={() => (immersed ? onimmerse() : manager.toggleFull(window.app))}
  >
    <div class="controls">
      <button class="close" aria-label="Close" title="Close" onclick={() => manager.close(window.app)}><X size={9} strokeWidth={3} /></button>
      <button class="minimize" aria-label="Minimize" title="Minimize" onclick={() => manager.minimize(window.app)}><Minus size={9} strokeWidth={3} /></button>
      <button class="zoom" aria-label={immersed ? 'Leave full screen' : 'Full screen'} title={immersed ? 'Leave full screen' : 'Full screen'} onclick={onimmerse}>
        {#if immersed}<Minimize2 size={9} strokeWidth={3} />{:else}<Maximize2 size={9} strokeWidth={3} />{/if}
      </button>
    </div>
    <span>{app.name}</span>
  </header>
  <div class="content">
    {#await content then { default: Content }}
      <Content {...props} />
    {:catch}
      <div class="failed">
        <p>{app.name} couldn't load.</p>
        <button onclick={() => (content = app.load())}>Try again</button>
      </div>
    {/await}
  </div>
  {#if window.snap !== 'full' && !immersed}
    {#each EDGES as edge (edge)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="edge {edge}" onpointerdown={(e) => startResize(e, edge)}></div>
    {/each}
  {/if}
</section>

<style>
  section {
    position: absolute;
    left: 0;
    top: 0;
    display: grid;
    grid-template-rows: 36px 1fr;
    background: var(--window-glass);
    backdrop-filter: blur(32px) saturate(1.8);
    border-radius: var(--radius-window);
    box-shadow: 0 0 0 1px var(--outline), 0 4px 16px rgb(0 0 0 / 0.18);
    animation: open 160ms cubic-bezier(0.2, 0.9, 0.3, 1);
    --outline: light-dark(rgb(0 0 0 / 0.18), rgb(255 255 255 / 0.16));
    contain: layout;
  }
  @keyframes open { from { scale: 0.96; opacity: 0; } }
  section[hidden] { display: none; }
  section.active { box-shadow: 0 0 0 1px var(--outline), inset 0 1px 0 var(--shine), 0 18px 56px rgb(0 0 0 / 0.36); }
  section.snapped { border-radius: 0; box-shadow: 0 0 0 1px var(--outline); }
  section.snapped .content { border-radius: 0; }
  header { display: grid; grid-template-columns: 74px 1fr 74px; align-items: center; user-select: none; touch-action: none; color: var(--muted); }
  /* The title bar waits above the top edge, below the menu bar when both are shown. */
  .immersed { grid-template-rows: 1fr; }
  .immersed header { position: absolute; z-index: 1; inset: var(--menubar) 0 auto; height: 36px; background: var(--window); border-bottom: 1px solid var(--line); transform: translateY(calc(-101% - var(--menubar))); transition: transform 160ms ease-out; }
  .immersed.peek header { transform: none; }
  .active header { color: var(--text); }
  header span { text-align: center; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .controls { display: flex; padding-left: 8px; }
  /* The button is larger than the dot it shows, so it is easier to hit. */
  .controls button { width: 21px; height: 26px; padding: 0; display: grid; place-items: center; border: 0; background: none; color: transparent; }
  .controls button :global(svg) { width: 13px; height: 13px; padding: 2px; border-radius: 50%; background: var(--line); }
  .active .close :global(svg), .controls:hover .close :global(svg) { background: #e5675c; }
  .active .minimize :global(svg), .controls:hover .minimize :global(svg) { background: #dfa83c; }
  .active .zoom :global(svg), .controls:hover .zoom :global(svg) { background: #56b05c; }
  .controls:hover button, .controls button:focus-visible { color: rgb(0 0 0 / 0.62); }
  .content { overflow: auto; min-height: 0; border-radius: 0 0 var(--radius-window) var(--radius-window); }
  .failed { padding: 20px; }
  .edge { position: absolute; touch-action: none; }
  .n, .s { left: 8px; right: 8px; height: 7px; cursor: ns-resize; }
  .e, .w { top: 8px; bottom: 8px; width: 7px; cursor: ew-resize; }
  .n { top: -4px; } .s { bottom: -4px; } .e { right: -4px; } .w { left: -4px; }
  .ne, .nw, .se, .sw { width: 13px; height: 13px; }
  .ne { top: -4px; right: -4px; cursor: nesw-resize; }
  .sw { bottom: -4px; left: -4px; cursor: nesw-resize; }
  .nw { top: -4px; left: -4px; cursor: nwse-resize; }
  .se { bottom: -4px; right: -4px; cursor: nwse-resize; }
</style>
