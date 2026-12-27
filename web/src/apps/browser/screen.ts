import RFB from '@novnc/novnc'
import { connectTo } from '../../api/web.ts'

/** Gives the phone's display one pixel for each real pixel here, so text is sharp on scaled screens. */
class SharpDisplay extends RFB {
  #resizing = false

  protected override _requestRemoteResize() {
    this.#resizing = true
    try {
      super._requestRemoteResize()
    } finally {
      this.#resizing = false
    }
  }

  protected override _screenSize() {
    const size = super._screenSize()
    if (!this.#resizing) return size
    return { w: Math.round(size.w * devicePixelRatio), h: Math.round(size.h * devicePixelRatio) }
  }
}

export interface ScreenEvents {
  /** The browser has drawn its window. */
  onready: () => void
  oncopy: (text: string) => void
  onclose: (code: number) => void
}

const READY_CHECK_MS = 100
const LETTER_V = 0x76
const CAPITAL_V = 0x56

/** The browser's window on the phone, drawn into `target`, with this computer's mouse and keyboard. */
export class Screen {
  readonly #display: SharpDisplay
  readonly #socket = connectTo('screen')
  readonly #listening = new AbortController()
  #timer: ReturnType<typeof setInterval> | undefined

  constructor(private readonly target: HTMLElement, events: ScreenEvents) {
    this.#socket.addEventListener('close', (e) => {
      this.#stopWaiting()
      if (!this.#listening.signal.aborted) events.onclose(e.code)
    })
    this.#display = new SharpDisplay(target, this.#socket, { shared: false })
    this.#display.scaleViewport = true
    this.#display.resizeSession = true
    this.#display.qualityLevel = 8
    this.#display.compressionLevel = 1
    this.#display.background = 'none'
    this.#display.addEventListener('clipboard', (e) => events.oncopy(e.detail.text))
    this.#display.addEventListener('connect', () => {
      this.#timer = setInterval(() => {
        if (!this.#hasDrawn()) return
        this.#stopWaiting()
        events.onready()
      }, READY_CHECK_MS)
    })
    const { signal } = this.#listening
    target.addEventListener('keydown', (e) => this.#beforePaste(e), { capture: true, signal })
    target.addEventListener('paste', (e) => this.#paste(e), { signal })
  }

  focus() {
    this.#display.focus({ preventScroll: true })
  }

  close() {
    this.#listening.abort()
    this.#stopWaiting()
    this.#display.disconnect()
  }

  #pasteKey = LETTER_V

  /** Keeps Ctrl+V from the display for a moment, so that this computer's clipboard gets there first. */
  #beforePaste(event: KeyboardEvent) {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.code !== 'KeyV') return
    this.#pasteKey = event.shiftKey ? CAPITAL_V : LETTER_V
    event.stopPropagation()
  }

  #paste(event: ClipboardEvent) {
    event.preventDefault()
    const text = event.clipboardData?.getData('text/plain')
    if (text) this.#display.clipboardPasteFrom(text)
    this.#display.sendKey(this.#pasteKey, 'KeyV')
  }

  #stopWaiting() {
    clearInterval(this.#timer)
  }

  /** The display is black until the browser's window covers it. */
  #hasDrawn() {
    const canvas = this.target.querySelector('canvas')
    if (!canvas?.width) return false
    const { data } = canvas.getContext('2d')!.getImageData(canvas.width >> 1, 8, 1, 1)
    return data[0]! + data[1]! + data[2]! > 0
  }
}
