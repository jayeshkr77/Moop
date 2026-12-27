import type { Part, SetupStatus } from './setup.svelte.ts'

/** Sent by the server when access is withdrawn on the phone. */
const REVOKED = 4401
const MAX_DELAY = 8000

export type ServerEvent =
  | { type: 'setup'; part: Part; status: SetupStatus }
  | { type: 'battery'; percent: number; charging: boolean }
export type ConnectionState = 'connecting' | 'online' | 'offline'

/** Keeps one live socket to the phone, reconnecting until told access is gone. */
export class Connection {
  state = $state<ConnectionState>('connecting')
  #socket: WebSocket | undefined
  #timer: ReturnType<typeof setTimeout> | undefined
  #delay = 500

  constructor(
    /** Asked after a failed attempt, because a refused socket gives no reason. */
    private readonly stillApproved: () => Promise<boolean>,
    private readonly onRevoked: () => void,
    private readonly onEvent: (event: ServerEvent) => void,
  ) {}

  open() {
    const socket = new WebSocket(`wss://${location.host}/api/events`)
    this.#socket = socket
    socket.onopen = () => {
      this.state = 'online'
      this.#delay = 500
    }
    socket.onmessage = (event) => this.onEvent(JSON.parse(event.data))
    socket.onclose = (event) => {
      if (socket !== this.#socket) return
      if (event.code === REVOKED) return this.onRevoked()
      this.state = 'offline'
      this.#timer = setTimeout(() => this.#retry(), this.#delay)
      this.#delay = Math.min(this.#delay * 2, MAX_DELAY)
    }
  }

  close() {
    clearTimeout(this.#timer)
    const socket = this.#socket
    this.#socket = undefined
    socket?.close()
  }

  async #retry() {
    const approved = await this.stillApproved().catch(() => true)
    if (approved) this.open()
    else this.onRevoked()
  }
}
