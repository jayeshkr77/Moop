/** Pure window geometry. Everything here is in CSS pixels, relative to the work area. */

export interface Rect {
  x: number
  y: number
  w: number
  h: number
}

export interface Size {
  w: number
  h: number
}

export type Snap =
  | 'left' | 'right' | 'full'
  | 'top-left' | 'top-right' | 'bottom-left' | 'bottom-right'

export type Edge = 'n' | 's' | 'e' | 'w' | 'ne' | 'nw' | 'se' | 'sw'

export const MIN_SIZE: Size = { w: 280, h: 160 }
/** How much title bar must stay reachable when a window is dragged off screen. */
const REACHABLE = 80
const TITLE_BAR = 36
const EDGE = 8
/** Height the dock takes at the bottom, which new windows stay clear of. */
const DOCK = 88
const CORNER = 80

export function snapRect(snap: Snap, area: Size): Rect {
  const w = Math.round(area.w / 2)
  const h = Math.round(area.h / 2)
  const right = { x: w, w: area.w - w }
  const bottom = { y: h, h: area.h - h }
  switch (snap) {
    case 'full': return { x: 0, y: 0, w: area.w, h: area.h }
    case 'left': return { x: 0, y: 0, w, h: area.h }
    case 'right': return { ...right, y: 0, h: area.h }
    case 'top-left': return { x: 0, y: 0, w, h }
    case 'top-right': return { ...right, y: 0, h }
    case 'bottom-left': return { x: 0, w, ...bottom }
    case 'bottom-right': return { ...right, ...bottom }
  }
}

/** Which snap a pointer at this position asks for, if any. */
export function snapAt(x: number, y: number, area: Size): Snap | null {
  const left = x < EDGE
  const right = x >= area.w - EDGE
  if (left || right) {
    const side = left ? 'left' : 'right'
    if (y < CORNER) return `top-${side}`
    if (y > area.h - CORNER) return `bottom-${side}`
    return side
  }
  return y < EDGE ? 'full' : null
}

/** Keeps a window's title bar reachable, shrinking the window if the area is smaller. */
export function clamp(rect: Rect, area: Size): Rect {
  const w = Math.max(Math.min(rect.w, area.w), Math.min(MIN_SIZE.w, area.w))
  const h = Math.max(Math.min(rect.h, area.h), Math.min(MIN_SIZE.h, area.h))
  const between = (v: number, low: number, high: number) => Math.max(low, Math.min(v, Math.max(low, high)))
  return {
    x: between(rect.x, REACHABLE - w, area.w - REACHABLE),
    y: between(rect.y, 0, area.h - TITLE_BAR),
    w,
    h,
  }
}

/** Resizes from an edge or corner while the opposite side stays put. */
export function resize(start: Rect, edge: Edge, dx: number, dy: number): Rect {
  const rect = { ...start }
  if (edge.includes('e')) rect.w = Math.max(MIN_SIZE.w, start.w + dx)
  if (edge.includes('s')) rect.h = Math.max(MIN_SIZE.h, start.h + dy)
  if (edge.includes('w')) {
    rect.w = Math.max(MIN_SIZE.w, start.w - dx)
    rect.x = start.x + start.w - rect.w
  }
  if (edge.includes('n')) {
    const y = Math.max(0, Math.min(start.y + dy, start.y + start.h - MIN_SIZE.h))
    rect.h = start.y + start.h - y
    rect.y = y
  }
  return rect
}

/** Places a new window near the centre, stepped so it does not hide the previous one. */
export function initialRect(size: Size, area: Size, openCount: number): Rect {
  const step = (openCount % 6) * 28
  const free = area.h - DOCK
  const h = Math.min(size.h, free - 16)
  return clamp({
    x: Math.round((area.w - size.w) / 2) + step,
    y: Math.min(Math.round((area.h - h) / 2.4) + step, Math.max(8, free - h)),
    w: size.w,
    h,
  }, area)
}
