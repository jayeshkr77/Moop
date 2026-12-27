import { call, get, post } from './http.ts'

export interface TerminalInfo {
  id: number
  folder: string
}

export interface TerminalSize {
  cols: number
  rows: number
}

export interface NewTerminal {
  folder?: string
  /** Typed into the shell once it starts. */
  input?: string
  size?: TerminalSize
}

const EXITED = 4404
const REVOKED = 4401
const RETRY_MS = 1000

export const listTerminals = () => get<TerminalInfo[]>('/api/terminals')
export const openTerminal = async (request: NewTerminal): Promise<TerminalInfo> =>
  (await post('/api/terminals', request)).json()
export const closeTerminal = (id: number) => call(`/api/terminals/${id}`, { method: 'DELETE' })

/** A live link to one shell. After a dropped connection the server replays recent output. */
export class TerminalLink {
  #socket: WebSocket | undefined
  #timer: ReturnType<typeof setTimeout> | undefined
  #size = ''
  #closed = false

  constructor(
    private readonly id: number,
    private readonly onoutput: (bytes: Uint8Array) => void,
    private readonly onexit: () => void,
  ) {
    this.#connect()
  }

  send(text: string) {
    if (this.#socket?.readyState === WebSocket.OPEN) this.#socket.send(new TextEncoder().encode(text))
  }

  resize(cols: number, rows: number) {
    this.#size = JSON.stringify({ cols, rows })
    if (this.#socket?.readyState === WebSocket.OPEN) this.#socket.send(this.#size)
  }

  close() {
    this.#closed = true
    clearTimeout(this.#timer)
    this.#socket?.close()
  }

  #connect() {
    const socket = new WebSocket(`wss://${location.host}/api/terminals/${this.id}/socket`)
    socket.binaryType = 'arraybuffer'
    socket.onopen = () => this.#size && socket.send(this.#size)
    socket.onmessage = (e) => this.onoutput(new Uint8Array(e.data))
    socket.onclose = (e) => {
      if (this.#closed || e.code === REVOKED) return
      if (e.code === EXITED) this.onexit()
      else this.#timer = setTimeout(() => this.#connect(), RETRY_MS)
    }
    this.#socket = socket
  }
}
