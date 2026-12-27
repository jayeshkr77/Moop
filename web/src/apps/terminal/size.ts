import type { TerminalSize } from '../../api/terminals.ts'

export const FONT = {
  fontFamily: "'Cascadia Mono', Consolas, ui-monospace, monospace",
  fontSize: 14,
  lineHeight: 1.15,
}

const KEY = 'moop.terminal-size'

export function rememberSize({ cols, rows }: TerminalSize) {
  try {
    localStorage.setItem(KEY, JSON.stringify({ cols, rows }))
  } catch {
    // Only a hint. The terminal corrects its size once it is on screen.
  }
}

/** The size a new terminal will probably have. Undefined if none was shown before. */
export function lastSize(): TerminalSize | undefined {
  try {
    const { cols, rows } = JSON.parse(localStorage.getItem(KEY) ?? 'null') ?? {}
    return cols > 0 && rows > 0 ? { cols, rows } : undefined
  } catch {
    return undefined
  }
}
