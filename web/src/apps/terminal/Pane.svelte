<script lang="ts">
  import { FitAddon } from '@xterm/addon-fit'
  import { WebglAddon } from '@xterm/addon-webgl'
  import { Terminal } from '@xterm/xterm'
  import '@xterm/xterm/css/xterm.css'
  import { TerminalLink } from '../../api/terminals.ts'
  import Menu, { type MenuItem } from '../../ui/Menu.svelte'
  import { theme } from '../../shell/theme.svelte.ts'
  import { terminalTheme } from './colors.ts'
  import { FONT, rememberSize } from './size.ts'

  let { id, visible, active, onexit, ontitle }: {
    id: number
    visible: boolean
    active: boolean
    onexit: () => void
    /** The shell reports its current folder this way. */
    ontitle: (title: string) => void
  } = $props()

  let terminal = $state.raw<Terminal>()
  let fit = $state.raw<FitAddon>()
  let menu = $state.raw<{ x: number; y: number; items: MenuItem[] } | null>(null)
  const systemDark = matchMedia('(prefers-color-scheme: dark)')

  function start(host: HTMLElement) {
    const term = new Terminal({
      ...FONT,
      cursorBlink: true,
      allowTransparency: true,
      scrollback: 5000,
      overviewRuler: { width: 9 },
      theme: terminalTheme(host),
    })
    const fitter = new FitAddon()
    term.loadAddon(fitter)
    term.open(host)
    try {
      const webgl = new WebglAddon()
      webgl.onContextLoss(() => webgl.dispose())
      term.loadAddon(webgl)
    } catch {
      // No WebGL. xterm's own renderer still works, only slower.
    }

    const link = new TerminalLink(id, (bytes) => term.write(bytes), () => onexit())
    term.onData((text) => link.send(text))
    term.onTitleChange((title) => ontitle(title))
    term.onResize((size) => {
      link.resize(size.cols, size.rows)
      rememberSize(size)
    })
    term.attachCustomKeyEventHandler((event) => {
      const key = event.key.toLowerCase()
      // Leave paste, and copy when text is selected, to the browser.
      if (event.ctrlKey && !event.altKey && key === 'v') return false
      if (event.ctrlKey && !event.altKey && key === 'c' && term.hasSelection()) return false
      // Window shortcuts belong to the desktop.
      return !(event.ctrlKey && event.altKey && key.startsWith('arrow'))
    })

    const recolor = () => (term.options.theme = terminalTheme(host))
    systemDark.addEventListener('change', recolor)
    const observer = new ResizeObserver(() => host.clientWidth && fitter.fit())
    observer.observe(host)
    fitter.fit()
    link.resize(term.cols, term.rows)
    rememberSize(term)
    terminal = term
    fit = fitter
    return () => {
      observer.disconnect()
      systemDark.removeEventListener('change', recolor)
      link.close()
      term.dispose()
    }
  }

  function openMenu(event: MouseEvent) {
    event.preventDefault()
    const term = terminal
    if (!term) return
    const items: MenuItem[] = [
      { label: 'Copy', action: () => copy(term), disabled: !term.hasSelection() },
      { label: 'Paste', action: () => paste(term) },
      { label: 'Select all', action: () => term.selectAll(), separated: true },
      { label: 'Clear', action: () => term.clear() },
    ]
    menu = { x: event.clientX, y: event.clientY, items }
  }

  async function copy(term: Terminal) {
    await navigator.clipboard.writeText(term.getSelection()).catch(() => {})
    term.clearSelection()
    term.focus()
  }

  async function paste(term: Terminal) {
    // The browser asks for permission the first time. Ctrl+V works without it.
    const text = await navigator.clipboard.readText().catch(() => '')
    if (text) term.paste(text)
    term.focus()
  }

  let host = $state<HTMLElement>()
  $effect(() => {
    void theme.choice
    if (terminal && host) terminal.options.theme = terminalTheme(host)
  })
  $effect(() => {
    if (!visible || !terminal) return
    fit?.fit()
    if (active) terminal.focus()
  })
</script>

<!-- After Ctrl+C copies, the selection goes away, so the next Ctrl+C interrupts again. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="pane" hidden={!visible} oncontextmenu={openMenu} oncopy={() => setTimeout(() => terminal?.clearSelection())}>
  <div class="host" bind:this={host} {@attach start}></div>
</div>
{#if menu}{#key menu}<Menu {...menu} onclose={() => (menu = null)} />{/key}{/if}

<style>
  .pane { position: absolute; inset: 0; padding: 10px 2px 8px 14px; }
  .pane[hidden] { display: none; }
  .host { height: 100%; }
  /* xterm paints this black, which shows as thin lines at the edges on scaled displays. */
  .host :global(.xterm-viewport) { background: transparent !important; }
</style>
