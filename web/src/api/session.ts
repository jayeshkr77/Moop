import { ApiError, get, post } from './http.ts'

export interface Session {
  device: string
  version: string
}

export interface PairingTicket {
  ticket: string
  code: string
}

export type PairingStatus = 'pending' | 'approved' | 'closed'

/** The current session, or null if this browser has not been approved. */
export async function getSession(): Promise<Session | null> {
  try {
    return await get<Session>('/api/session')
  } catch (e) {
    if (e instanceof ApiError && e.status === 401) return null
    throw e
  }
}

export const requestPairing = async (): Promise<PairingTicket> => (await post('/api/pair')).json()

export const pairingStatus = async (ticket: string): Promise<PairingStatus> =>
  (await (await post('/api/pair/status', { ticket })).json()).status
