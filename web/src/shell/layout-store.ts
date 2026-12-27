import type { LayoutStore } from './windows.svelte.ts'

const KEY = 'moop.windows'

/** Remembers the window layout in this browser. */
export const browserLayout: LayoutStore = {
  load() {
    try {
      return JSON.parse(localStorage.getItem(KEY) ?? 'null')
    } catch {
      return null
    }
  },
  save(windows) {
    try {
      localStorage.setItem(KEY, JSON.stringify(windows))
    } catch {
      // Storage may be full or disabled. The layout just won't be remembered.
    }
  },
}
