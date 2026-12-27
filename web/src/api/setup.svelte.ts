import { post } from './http.ts'

export type SetupStatus =
  | { state: 'missing' }
  | { state: 'running'; step: string; detail: string }
  | { state: 'failed'; message: string }
  | { state: 'ready' }

/** Things that can be installed on the phone, each on its own. */
export type Part = 'tools' | 'browser'

/** What is installed. Updated by events from the phone. */
class Setup {
  parts = $state<Partial<Record<Part, SetupStatus>>>({})

  async start(part: Part) {
    try {
      await post(`/api/setup/${part}`)
    } catch (e) {
      this.parts[part] = { state: 'failed', message: (e as Error).message }
    }
  }
}

export const setup = new Setup()
