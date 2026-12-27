import { call } from './http.ts'

/** How the phone is doing. Mirrors server/crates/core/src/monitor.rs. Sizes are in bytes. */
export interface Snapshot {
  cores: Core[]
  cpu_celsius: number | null
  memory: { total: number; available: number; swap_total: number; swap_free: number }
  storage: { total: number; free: number }
  processes: Process[]
  device: DeviceStatus | null
}

export interface Core {
  /** From 0 to 1. */
  usage: number
  mhz: number
  max_mhz: number
}

export interface Process {
  pid: number
  name: string
  command: string
  /** 1 is one core fully used. */
  cpu: number
  memory: number
  can_end: boolean
}

export interface DeviceStatus {
  model: string
  android: string
  chip: string
  uptime_seconds: number
  battery: Battery
  /** Totals since the phone started. */
  received: number
  sent: number
}

export interface Battery {
  percent: number
  charging: boolean
  status: string
  source: string | null
  health: string
  technology: string
  celsius: number
  volts: number
  milliamps: number
  charge_mah: number | null
  design_mah: number | null
  minutes_to_full: number | null
}

const REVOKED = 4401
const RETRY_MS = 1000

/** Calls `onsnapshot` about once a second until the returned function is called. */
export function watchPhone(onsnapshot: (snapshot: Snapshot) => void): () => void {
  let socket: WebSocket
  let timer: ReturnType<typeof setTimeout>
  let stopped = false
  const connect = () => {
    socket = new WebSocket(`wss://${location.host}/api/monitor/socket`)
    socket.onmessage = ({ data }) => onsnapshot(JSON.parse(data as string))
    socket.onclose = ({ code }) => {
      if (!stopped && code !== REVOKED) timer = setTimeout(connect, RETRY_MS)
    }
  }
  connect()
  return () => {
    stopped = true
    clearTimeout(timer)
    socket.close()
  }
}

export const endProcess = (pid: number) => call(`/api/monitor/processes/${pid}`, { method: 'DELETE' })
