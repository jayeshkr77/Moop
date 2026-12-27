/** The parts of noVNC that Moop uses. The package has no types of its own. */
declare module '@novnc/novnc' {
  interface RFBEvents {
    connect: CustomEvent
    clipboard: CustomEvent<{ text: string }>
  }

  export default class RFB {
    constructor(target: HTMLElement, channel: WebSocket, options?: { shared?: boolean })
    scaleViewport: boolean
    resizeSession: boolean
    qualityLevel: number
    compressionLevel: number
    background: string
    focus(options?: FocusOptions): void
    disconnect(): void
    sendKey(keysym: number, code: string, down?: boolean): void
    clipboardPasteFrom(text: string): void
    addEventListener<K extends keyof RFBEvents>(type: K, listener: (event: RFBEvents[K]) => void): void
    /** Internal. The display's size in units of length, and the request to match it. */
    protected _screenSize(): { w: number; h: number }
    protected _requestRemoteResize(): void
  }
}
