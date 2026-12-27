import { expect, it } from 'vitest'
import { schedule } from '../src/apps/browser/sound.ts'

it('plays pieces back to back, restarts after a gap and drops what is too late', () => {
  expect(schedule(10, 0)).toBeCloseTo(10.08)
  expect(schedule(10, 10.1)).toBe(10.1)
  expect(schedule(10, 10.4)).toBeNull()
})
