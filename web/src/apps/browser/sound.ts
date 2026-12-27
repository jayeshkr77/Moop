import { connectTo } from '../../api/web.ts'

const RATE = 48_000
/** Enough to hide small delays on the network, too little to notice against the picture. */
const HEAD_START = 0.08
const LONGEST_WAIT = 0.35

/** When to play the next piece of sound, given when the last one ends. Null means skip it to catch up. */
export function schedule(now: number, end: number): number | null {
  if (end < now) return now + HEAD_START
  return end - now > LONGEST_WAIT ? null : end
}

/** Plays the sound of the phone's browser on this computer. */
export class Sound {
  readonly #context = new AudioContext({ sampleRate: RATE, latencyHint: 'interactive' })
  readonly #socket = connectTo('sound')
  #end = 0

  constructor() {
    this.#socket.binaryType = 'arraybuffer'
    this.#socket.onmessage = ({ data }) => this.#play(new Int16Array(data as ArrayBuffer))
  }

  /** Browsers only allow sound after a click or a key press. */
  allow() {
    if (this.#context.state === 'suspended') this.#context.resume().catch(() => {})
  }

  close() {
    this.#socket.close()
    this.#context.close().catch(() => {})
  }

  #play(samples: Int16Array) {
    if (this.#context.state !== 'running') return
    const start = schedule(this.#context.currentTime, this.#end)
    if (start === null) return
    const buffer = this.#context.createBuffer(2, samples.length / 2, RATE)
    for (const side of [0, 1]) {
      const channel = buffer.getChannelData(side)
      for (let i = 0; i < channel.length; i++) channel[i] = samples[i * 2 + side]! / 32768
    }
    const source = this.#context.createBufferSource()
    source.buffer = buffer
    source.connect(this.#context.destination)
    source.start(start)
    this.#end = start + buffer.duration
  }
}
