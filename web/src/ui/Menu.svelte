<script lang="ts" module>
  export interface MenuItem {
    label: string
    action: () => void
    disabled?: boolean
    danger?: boolean
    /** Draws a line above this item. */
    separated?: boolean
  }
</script>

<script lang="ts">
  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props()

  /** A popover is drawn above every window and closes itself on outside clicks and Escape. */
  function show(menu: HTMLElement) {
    menu.showPopover()
    const { width, height } = menu.getBoundingClientRect()
    menu.style.left = `${Math.max(0, Math.min(x, innerWidth - width - 4))}px`
    menu.style.top = `${Math.max(0, Math.min(y, innerHeight - height - 4))}px`
    menu.querySelector<HTMLElement>('button:enabled')?.focus()
  }

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (!step) return
    event.preventDefault()
    const buttons = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('button:enabled')]
    const next = buttons.indexOf(document.activeElement as HTMLElement) + step
    buttons.at(next % buttons.length)?.focus()
  }
</script>

<div popover="auto" role="menu" tabindex="-1" {@attach show} {onkeydown} ontoggle={(e) => { if (e.newState === 'closed') onclose() }}>
  {#each items as item (item.label)}
    <button
      class={['bare', { danger: item.danger, separated: item.separated }]}
      role="menuitem"
      disabled={item.disabled}
      onclick={() => { onclose(); item.action() }}
    >{item.label}</button>
  {/each}
</div>

<style>
  div { position: fixed; margin: 0; inset: auto; min-width: 180px; padding: 5px; background: var(--menu-glass); backdrop-filter: blur(28px) saturate(1.8); color: var(--text); border: 1px solid var(--glass-line); border-radius: 10px; box-shadow: inset 0 1px 0 var(--shine), 0 0 0 0.5px rgb(0 0 0 / 0.2), 0 10px 32px rgb(0 0 0 / 0.26); }
  div:popover-open { display: grid; }
  button.bare { padding: 5px 10px; text-align: left; display: block; }
  button.bare:enabled:is(:hover, :focus-visible) { outline: none; background: var(--accent); color: var(--on-accent); }
  button:disabled { color: var(--muted); opacity: 0.6; }
  button.danger { color: var(--danger); }
  button.danger:enabled:is(:hover, :focus-visible) { background: var(--danger); color: var(--surface); }
  .separated { margin-top: 9px; position: relative; }
  .separated::before { content: ''; position: absolute; inset: -5px 4px auto; border-top: 1px solid var(--glass-line); }
</style>
