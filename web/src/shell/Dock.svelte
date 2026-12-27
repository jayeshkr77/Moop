<script lang="ts">
  import type { Component } from 'svelte'
  import AppIcon from '../ui/AppIcon.svelte'
  import AppsIcon from '../ui/icons/AppsIcon.svelte'
  import { apps, type AppDefinition } from './registry.ts'
  import type { WindowManager } from './windows.svelte.ts'

  let { manager, launch, drawerOpen, ontoggledrawer }: {
    manager: WindowManager
    launch: (app: string) => void
    drawerOpen: boolean
    ontoggledrawer: () => void
  } = $props()

  // Steps aside for windows that fill the bottom of the screen. Touching the edge brings it back.
  const inTheWay = $derived(
    !drawerOpen && (manager.immersed !== null || manager.windows.some((w) => !w.minimized && w.snap && !w.snap.startsWith('top-'))),
  )
  let summoned = $state(false)

  function press(app: AppDefinition) {
    if (manager.active?.app === app.id && !drawerOpen) manager.minimize(app.id)
    else launch(app.id)
  }
</script>

{#snippet item(name: string, icon: Component, open: boolean, onclick: () => void)}
  <button class={['bare', { open }]} aria-label={name} {onclick}>
    <span class="icon"><AppIcon {icon} size={50} /></span>
    <span class="tip" aria-hidden="true">{name}</span>
  </button>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={['zone', { away: inTheWay && !summoned }]} onpointerleave={() => (summoned = false)}>
  <div class="edge" onpointerenter={() => (summoned = true)}></div>
  <!-- Keeps the keyboard in the front window when a button is clicked. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <nav aria-label="Dock" onmousedown={(e) => e.preventDefault()}>
    {@render item('Apps', AppsIcon, false, ontoggledrawer)}
    {#each apps as app (app.id)}{@render item(app.name, app.icon, manager.find(app.id) !== undefined, () => press(app))}{/each}
  </nav>
</div>

<style>
  .zone { position: absolute; z-index: 1; inset: auto 0 0; display: grid; justify-items: center; pointer-events: none; }
  .edge { position: absolute; inset: auto 0 0; height: 5px; pointer-events: auto; }
  nav { pointer-events: auto; display: flex; gap: 8px; margin-bottom: 8px; padding: 7px 9px 10px; background: var(--glass); backdrop-filter: blur(28px) saturate(1.8); border: 1px solid var(--glass-line); border-radius: 20px; box-shadow: inset 0 1px 0 var(--shine), 0 8px 30px rgb(0 0 0 / 0.24); transition: transform 150ms ease-out; }
  .away nav:not(:focus-within) { transform: translateY(calc(100% + 12px)); }
  button { position: relative; border-radius: 12px; }
  button.bare:hover { background: none; }
  .icon { will-change: transform; transform-origin: bottom; transition: transform 130ms ease-out; }
  button:hover .icon { transform: scale(1.22); }
  button:hover + button .icon, button:has(+ button:hover) .icon { transform: scale(1.08); }
  button:active { filter: brightness(0.85); }
  .open::after { content: ''; position: absolute; bottom: -7px; width: 4px; height: 4px; border-radius: 50%; background: var(--text); }
  .tip { position: absolute; bottom: calc(100% + 20px); padding: 3px 11px; border-radius: 7px; background: var(--surface); border: 1px solid var(--line); box-shadow: 0 3px 12px rgb(0 0 0 / 0.2); white-space: nowrap; visibility: hidden; pointer-events: none; }
  button:hover .tip, button:focus-visible .tip { visibility: visible; }
</style>
