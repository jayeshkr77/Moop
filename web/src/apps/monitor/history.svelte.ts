import type { Snapshot } from '../../api/monitor.ts'

export interface Reading {
  at: number
  /** All cores together, from 0 to 1. */
  processor: number
  memoryUsed: number
  /** Watts into the battery, or out of it when negative. */
  power: number
  /** Bytes per second. */
  received: number
  sent: number
}

/** Two minutes at one reading a second. */
export const KEPT = 120
/** Totals from Android arrive on their own clock, so rates are taken over a few readings. */
const RATE_SPAN = 3

export const processorUse = (s: Snapshot) => s.cores.reduce((sum, c) => sum + c.usage, 0) / (s.cores.length || 1)

export const batteryPower = (s: Snapshot) => {
  const battery = s.device?.battery
  return battery ? (battery.volts * battery.milliamps * (battery.charging ? 1 : -1)) / 1000 : 0
}

/** Recent readings, oldest first. */
export class History {
  readings = $state.raw<Reading[]>([])
  #totals: { at: number; received: number; sent: number }[] = []

  add(snapshot: Snapshot, at: number) {
    const { memory, device } = snapshot
    const reading: Reading = {
      at,
      processor: processorUse(snapshot),
      memoryUsed: memory.total - memory.available,
      power: batteryPower(snapshot),
      ...this.#rates(at, device?.received ?? 0, device?.sent ?? 0),
    }
    this.readings = [...this.readings, reading].slice(-KEPT)
  }

  #rates(at: number, received: number, sent: number) {
    // Zero means Android hasn't reported yet, which must not look like a burst of traffic.
    if (!received) return { received: 0, sent: 0 }
    this.#totals = [...this.#totals, { at, received, sent }].slice(-RATE_SPAN - 1)
    const first = this.#totals[0]!
    const seconds = (at - first.at) / 1000
    if (seconds <= 0) return { received: 0, sent: 0 }
    return {
      received: Math.max(0, received - first.received) / seconds,
      sent: Math.max(0, sent - first.sent) / seconds,
    }
  }
}
