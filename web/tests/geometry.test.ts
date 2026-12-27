import { describe, expect, it } from 'vitest'
import { MIN_SIZE, clamp, initialRect, resize, snapAt, snapRect } from '../src/shell/geometry.ts'

const area = { w: 1365, h: 727 }

describe('snapping', () => {
  it('splits an odd width without a gap or overlap', () => {
    const left = snapRect('left', area)
    const right = snapRect('right', area)
    expect(left.x + left.w).toBe(right.x)
    expect(right.x + right.w).toBe(area.w)
  })
  it('covers the whole area with four quarters', () => {
    const corners = ['top-left', 'top-right', 'bottom-left', 'bottom-right'] as const
    const covered = corners.map((c) => snapRect(c, area)).reduce((sum, r) => sum + r.w * r.h, 0)
    expect(covered).toBe(area.w * area.h)
  })
  it('chooses a zone from the pointer position', () => {
    expect(snapAt(0, 400, area)).toBe('left')
    expect(snapAt(area.w - 1, 10, area)).toBe('top-right')
    expect(snapAt(600, 0, area)).toBe('full')
    expect(snapAt(600, 300, area)).toBeNull()
  })
})

describe('clamp', () => {
  it('keeps the title bar reachable', () => {
    const r = clamp({ x: 5000, y: -300, w: 400, h: 300 }, area)
    expect(r.x).toBeLessThan(area.w)
    expect(r.y).toBe(0)
  })
  it('fits a large window into a small screen', () => {
    const r = clamp({ x: 0, y: 0, w: 2000, h: 2000 }, area)
    expect([r.w, r.h]).toEqual([area.w, area.h])
  })
})

describe('resize', () => {
  const start = { x: 100, y: 100, w: 400, h: 300 }
  it('keeps the opposite edge fixed when shrinking past the minimum', () => {
    const r = resize(start, 'nw', 1000, 1000)
    expect([r.w, r.h]).toEqual([MIN_SIZE.w, MIN_SIZE.h])
    expect([r.x + r.w, r.y + r.h]).toEqual([500, 400])
  })
  it('never moves the title bar above the screen', () => {
    const r = resize(start, 'n', 0, -500)
    expect(r.y).toBe(0)
    expect(r.y + r.h).toBe(400)
  })
})

it('steps new windows so they do not cover each other', () => {
  expect(initialRect({ w: 500, h: 400 }, area, 0)).not.toEqual(initialRect({ w: 500, h: 400 }, area, 1))
})
