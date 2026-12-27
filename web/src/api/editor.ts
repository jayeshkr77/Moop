import { call } from './http.ts'

/** Starts VS Code on the phone if it isn't running, and resolves once it answers. */
export const wakeEditor = () => call('/code/healthz')

/** The address of VS Code with a folder, and optionally a file in it, open. */
export function editorUrl(host: string, folder: string, file?: string): string {
  const query = new URLSearchParams({ folder })
  if (file) query.set('payload', JSON.stringify([['openFile', `vscode-remote://${host}${encodeURI(file)}`]]))
  return `/code/?${query}`
}
