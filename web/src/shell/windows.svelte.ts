import { clamp, initialRect, snapRect, type Rect, type Size, type Snap } from './geometry.ts'

export interface AppWindow {
  readonly app: string
  /** Position when neither snapped nor maximized. */
  rect: Rect
  snap: Snap | null
  minimized: boolean
  z: number
}

export interface LayoutStore {
  load(): unknown
  save(windows: AppWindow[]): void
}

/** Owns which windows are open, where they are and which one is in front. */
export class WindowManager {
  windows = $state<AppWindow[]>([])
  area = $state<Size>({ w: 0, h: 0 })
  active = $derived(
    this.windows.filter((w) => !w.minimized).reduce<AppWindow | null>((top, w) => (!top || w.z > top.z ? w : top), null),
  )

  #immersed = $state<string | null>(null)
  /** The front window, while it covers everything including the menu bar. */
  immersed = $derived(this.active?.app === this.#immersed ? this.active : null)

  constructor(private readonly store: LayoutStore, private readonly knows: (app: string) => boolean) {}

  /** Call once the work area has been measured. Returns false if there was nothing to restore. */
  restore(area: Size): boolean {
    this.area = area
    const saved = this.store.load()
    if (Array.isArray(saved)) this.windows = saved.filter((w) => isWindow(w) && this.knows(w.app))
    for (const w of this.windows) w.rect = clamp(w.rect, area)
    return this.windows.length > 0
  }

  setArea(area: Size) {
    this.area = area
    for (const w of this.windows) w.rect = clamp(w.rect, area)
  }

  /** Where the window is drawn right now. */
  frame(window: AppWindow): Rect {
    if (window === this.immersed) return snapRect('full', this.area)
    return window.snap ? snapRect(window.snap, this.area) : window.rect
  }

  /** Lasts until another window comes to the front. */
  immerse(app: string | null) {
    this.#immersed = app
  }

  /** Opens an app, or brings its existing window forward. */
  open(app: string, size: Size) {
    const existing = this.find(app)
    if (existing) return this.focus(app)
    this.immerse(null)
    const rect = initialRect(size, this.area, this.windows.length)
    this.windows.push({ app, rect, snap: null, minimized: false, z: this.#top() + 1 })
    this.save()
  }

  close(app: string) {
    if (app === this.#immersed) this.immerse(null)
    this.windows = this.windows.filter((w) => w.app !== app)
    this.save()
  }

  focus(app: string) {
    const window = this.find(app)
    if (!window) return
    if (app !== this.#immersed) this.immerse(null)
    if (!window.minimized && window === this.active) return
    window.minimized = false
    window.z = this.#top() + 1
    this.save()
  }

  minimize(app: string) {
    if (app === this.#immersed) this.immerse(null)
    this.#change(app, (w) => (w.minimized = true))
  }

  snap(app: string, snap: Snap | null) {
    this.#change(app, (w) => (w.snap = snap))
  }

  toggleFull(app: string) {
    this.#change(app, (w) => (w.snap = w.snap === 'full' ? null : 'full'))
  }

  /** Moves or resizes. Call save() when the gesture ends. */
  place(app: string, rect: Rect) {
    const window = this.find(app)
    if (!window) return
    window.snap = null
    window.rect = rect
  }

  settle(app: string) {
    this.#change(app, (w) => (w.rect = clamp(w.rect, this.area)))
  }

  find(app: string) {
    return this.windows.find((w) => w.app === app)
  }

  save() {
    this.store.save($state.snapshot(this.windows))
  }

  #change(app: string, change: (window: AppWindow) => void) {
    const window = this.find(app)
    if (!window) return
    change(window)
    this.save()
  }

  #top() {
    return this.windows.reduce((top, w) => Math.max(top, w.z), 0)
  }
}

function isWindow(value: unknown): value is AppWindow {
  const w = value as AppWindow
  return typeof w?.app === 'string' && typeof w.z === 'number' && !!w.rect
    && [w.rect.x, w.rect.y, w.rect.w, w.rect.h].every(Number.isFinite)
}
