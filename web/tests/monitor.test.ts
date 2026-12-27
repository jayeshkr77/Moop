import { expect, it } from 'vitest'
import { editorUrl } from '../src/api/editor.ts'
import type { Snapshot } from '../src/api/monitor.ts'
import { duration, memory, niceCeiling } from '../src/apps/monitor/format.ts'
import { History, KEPT } from '../src/apps/monitor/history.svelte.ts'

const snapshot = (received: number): Snapshot => ({
  cores: [{ usage: 0.5, mhz: 1000, max_mhz: 2000 }, { usage: 0.1, mhz: 1000, max_mhz: 2000 }],
  cpu_celsius: 40,
  memory: { total: 100, available: 40, swap_total: 0, swap_free: 0 },
  storage: { total: 1, free: 1 },
  processes: [],
  device: {
    model: '', android: '', chip: '', uptime_seconds: 1, received, sent: 0,
    battery: {
      percent: 50, charging: false, status: '', source: null, health: '', technology: '', celsius: 30,
      volts: 4, milliamps: 500, charge_mah: null, design_mah: null, minutes_to_full: null,
    },
  },
})

it('turns totals into rates and forgets old readings', () => {
  const history = new History()
  history.add(snapshot(0), 0)
  history.add(snapshot(5_000_000), 1000)
  expect(history.readings.at(-1)!.received).toBe(0)
  history.add(snapshot(5_002_000), 2000)
  expect(history.readings.at(-1)).toMatchObject({ received: 2000, memoryUsed: 60, power: -2 })
  expect(history.readings.at(-1)!.processor).toBeCloseTo(0.3)
  for (let i = 0; i < KEPT + 5; i++) history.add(snapshot(5_002_000), 3000 + i * 1000)
  expect(history.readings).toHaveLength(KEPT)
  expect(history.readings.at(-1)!.received).toBe(0)
})

it('formats readings', () => {
  expect(duration(59)).toBe('0 min')
  expect(duration(3 * 3600 + 120)).toBe('3 h 2 min')
  expect(duration(50 * 3600)).toBe('2 d 2 h')
  expect(memory(1.5 * 2 ** 30)).toBe('1.5 GB')
  expect(niceCeiling(3, 1)).toBe(5)
  expect(niceCeiling(0, 5)).toBe(5)
  expect(niceCeiling(1200, 1)).toBe(2000)
})

it('escapes folders and files in the address of VS Code', () => {
  const url = new URL(editorUrl('192.168.1.50:8443', '/home/a b&c', '/home/a b&c/x y.py'), 'https://phone')
  expect(url.pathname).toBe('/code/')
  expect(url.searchParams.get('folder')).toBe('/home/a b&c')
  expect(JSON.parse(url.searchParams.get('payload')!)).toEqual([
    ['openFile', 'vscode-remote://192.168.1.50:8443/home/a%20b&c/x%20y.py'],
  ])
})
