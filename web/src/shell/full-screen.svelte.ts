/** The browser has no types for this yet, and only Chrome and Edge support it. */
type Keyboard = { lock?: (keys?: string[]) => Promise<void> }

/** Whether Moop covers the computer's whole screen. */
class FullScreen {
  on = $state(document.fullscreenElement !== null)

  constructor() {
    document.addEventListener('fullscreenchange', () => (this.on = document.fullscreenElement !== null))
  }

  async enter() {
    try {
      await document.documentElement.requestFullscreen()
      // Lets VS Code and the terminal have Escape and Ctrl+W. Holding Escape still leaves full screen.
      await (navigator as { keyboard?: Keyboard }).keyboard?.lock?.()
    } catch {
      // The browser refused. Moop still works in its tab.
    }
  }

  leave() {
    if (this.on) document.exitFullscreen().catch(() => {})
  }

  toggle() {
    if (this.on) this.leave()
    else this.enter()
  }
}

export const fullScreen = new FullScreen()
