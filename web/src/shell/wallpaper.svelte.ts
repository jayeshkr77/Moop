export const BUILT_IN = ['ridge', 'dunes', 'tide', 'night'] as const
export const COLORS = ['#2f5d62', '#3d5a80', '#6b4e71', '#8c4a3b', '#b08948', '#5f6f52', '#8a9499', '#22282b']

export type Wallpaper =
  | { kind: 'built-in'; name: (typeof BUILT_IN)[number] }
  | { kind: 'color'; value: string }
  /** A file on the phone. */
  | { kind: 'image' | 'video'; path: string; modified: number }

const KEY = 'moop.wallpaper'
const DEFAULT: Wallpaper = { kind: 'built-in', name: 'ridge' }

function load(): Wallpaper {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Wallpaper | null
    if (saved?.kind === 'built-in' && BUILT_IN.includes(saved.name)) return saved
    if (saved?.kind === 'color' && /^#[0-9a-f]{6}$/i.test(saved.value)) return saved
    if ((saved?.kind === 'image' || saved?.kind === 'video') && typeof saved.path === 'string') return saved
  } catch {
    // Damaged or unavailable storage: use the default.
  }
  return DEFAULT
}

/** The desktop background, remembered in this browser. */
class WallpaperChoice {
  current = $state.raw<Wallpaper>(load())

  set(wallpaper: Wallpaper) {
    this.current = wallpaper
    try {
      localStorage.setItem(KEY, JSON.stringify(wallpaper))
    } catch {
      // The choice lasts until the page closes.
    }
  }

  reset() {
    this.set(DEFAULT)
  }
}

export const wallpaper = new WallpaperChoice()
