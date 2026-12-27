import { post } from './http.ts'

/** Why the phone ended a connection to its browser. */
export const REPLACED = 4409
export const CLOSED = 4410
export const REVOKED = 4401

/** Starts the phone's browser if it isn't running. `scale` is how many pixels one unit of length gets. */
export const startBrowser = (scale: number) => post('/api/web/start', { scale })

/** A live connection to the browser's display (RFB) or its sound. */
export const connectTo = (what: 'screen' | 'sound') => new WebSocket(`wss://${location.host}/api/web/${what}`)
