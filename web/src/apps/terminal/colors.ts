import type { ITheme } from '@xterm/xterm'

// Both sets keep at least 4.5:1 contrast against the window background.
const LIGHT: ITheme = {
  black: '#1a1f20', red: '#a3302a', green: '#2b6a2f', yellow: '#7a5600', blue: '#23599c', magenta: '#83398a', cyan: '#1c6470', white: '#586365',
  brightBlack: '#586365', brightRed: '#b53a33', brightGreen: '#33753a', brightYellow: '#866000', brightBlue: '#2d66ae', brightMagenta: '#93459b', brightCyan: '#23707d', brightWhite: '#1a1f20',
}
const DARK: ITheme = {
  black: '#353b3d', red: '#e88a80', green: '#92c48b', yellow: '#d8b86a', blue: '#8ab4e8', magenta: '#cf9fd6', cyan: '#7cc4cf', white: '#cfd5d5',
  brightBlack: '#98a3a5', brightRed: '#f2a098', brightGreen: '#a8d6a1', brightYellow: '#e6ca85', brightBlue: '#a3c6f2', brightMagenta: '#deb4e4', brightCyan: '#96d6e0', brightWhite: '#f2f5f5',
}

/** The page's own colours, as they apply to `element` right now. */
export function terminalTheme(element: HTMLElement): ITheme {
  const resolve = (value: string) => {
    const probe = document.createElement('i')
    probe.style.color = value
    element.append(probe)
    const color = getComputedStyle(probe).color
    probe.remove()
    return color
  }
  const dark = resolve('light-dark(#ffffff, #000000)') === 'rgb(0, 0, 0)'
  return {
    ...(dark ? DARK : LIGHT),
    // The window's glass shows through.
    background: '#00000000',
    foreground: resolve('var(--text)'),
    cursor: resolve('var(--accent)'),
    cursorAccent: resolve('var(--surface)'),
    overviewRulerBorder: '#00000000',
    scrollbarSliderBackground: dark ? '#ffffff26' : '#00000026',
    scrollbarSliderHoverBackground: dark ? '#ffffff40' : '#00000040',
    scrollbarSliderActiveBackground: dark ? '#ffffff59' : '#00000059',
    selectionBackground: dark ? '#3f5f58' : '#bcd8d1',
  }
}
