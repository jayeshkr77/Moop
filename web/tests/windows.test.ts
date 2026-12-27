import { beforeEach, expect, it } from 'vitest'
import { WindowManager, type AppWindow } from '../src/shell/windows.svelte.ts'

const size = { w: 500, h: 400 }
const area = { w: 1366, h: 728 }
let saved: unknown
let manager: WindowManager

const create = () => {
  const m = new WindowManager(
    { load: () => saved, save: (w: AppWindow[]) => (saved = structuredClone(w)) },
    (app) => app !== 'removed',
  )
  m.restore(area)
  return m
}

beforeEach(() => {
  saved = null
  manager = create()
})

it('opens an app once and brings it forward after that', () => {
  manager.open('files', size)
  manager.open('terminal', size)
  manager.open('files', size)
  expect(manager.windows).toHaveLength(2)
  expect(manager.active?.app).toBe('files')
})

it('activates the next window when the front one is minimized', () => {
  manager.open('files', size)
  manager.open('terminal', size)
  manager.minimize('terminal')
  expect(manager.active?.app).toBe('files')
  manager.focus('terminal')
  expect(manager.active?.app).toBe('terminal')
})

it('returns to its previous place after being maximized', () => {
  manager.open('files', size)
  const before = manager.frame(manager.find('files')!)
  manager.toggleFull('files')
  expect(manager.frame(manager.find('files')!)).toEqual({ x: 0, y: 0, ...area })
  manager.toggleFull('files')
  expect(manager.frame(manager.find('files')!)).toEqual(before)
})

it('covers everything until another window comes forward', () => {
  manager.open('files', size)
  manager.open('terminal', size)
  const before = manager.frame(manager.find('terminal')!)
  manager.immerse('terminal')
  expect(manager.immersed?.app).toBe('terminal')
  expect(manager.frame(manager.find('terminal')!)).toEqual({ x: 0, y: 0, ...area })
  manager.focus('files')
  expect(manager.immersed).toBeNull()
  manager.focus('terminal')
  expect(manager.immersed).toBeNull()
  expect(manager.frame(manager.find('terminal')!)).toEqual(before)
})

it('restores the layout after a reload', () => {
  manager.open('files', size)
  manager.snap('files', 'left')
  expect(create().find('files')?.snap).toBe('left')
})

it('ignores damaged layouts and apps that no longer exist', () => {
  saved = [{ app: 'files' }, null, { app: 'removed', z: 1, rect: { x: 0, y: 0, w: 300, h: 300 } }]
  expect(create().windows).toEqual([])
  saved = 'nonsense'
  expect(create().windows).toEqual([])
})
