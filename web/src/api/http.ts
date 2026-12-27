export class ApiError extends Error {
  constructor(readonly status: number, message: string) {
    super(message)
  }
}

const UNREACHABLE = "Can't reach the phone."

/** Sends a request and turns every failure into an ApiError with a message fit to show. */
export async function call(path: string, options?: RequestInit): Promise<Response> {
  const response = await fetch(path, options).catch(() => {
    throw new ApiError(0, UNREACHABLE)
  })
  if (response.ok) return response
  const body = await response.json().catch(() => null)
  throw new ApiError(response.status, body?.error ?? `The phone answered with error ${response.status}.`)
}

export const get = async <T>(path: string): Promise<T> => (await call(path)).json()

export const post = (path: string, body: unknown = {}) =>
  call(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
