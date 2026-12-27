import { ApiError, get, post } from './http.ts'

export interface Place {
  name: string
  path: string
  kind: 'home' | 'storage' | 'camera' | 'screenshots' | 'pictures' | 'videos' | 'downloads' | 'documents' | 'music'
  /** False while the phone's owner has not allowed access. */
  readable: boolean
}

export interface Entry {
  name: string
  kind: 'folder' | 'file'
  size: number
  /** Seconds since the Unix epoch. */
  modified: number
}

const at = (path: string) => `path=${encodeURIComponent(path)}`

export const places = () => get<Place[]>('/api/files/places')
export const list = (folder: string) => get<Entry[]>(`/api/files/list?${at(folder)}`)
export const createFolder = (path: string) => post('/api/files/create-folder', { path })
export const createFile = (path: string) => post('/api/files/create-file', { path })
export const rename = (path: string, name: string) => post('/api/files/rename', { path, name })
export const copy = (paths: string[], folder: string) => post('/api/files/copy', { paths, folder })
export const move = (paths: string[], folder: string) => post('/api/files/move', { paths, folder })
export const remove = (paths: string[]) => post('/api/files/delete', { paths })
export const viewUrl = (path: string) => `/api/files/view?${at(path)}`
export const downloadUrl = (path: string) => `/api/files/download?${at(path)}`
/** One file as it is. A folder, or several items, as a zip. */
export const downloadAllUrl = (paths: string[]) =>
  paths.length === 1 ? downloadUrl(paths[0]!) : `/api/files/download?paths=${encodeURIComponent(JSON.stringify(paths))}`
/** `modified` makes the address change when the file does, so the browser can keep the picture. */
export const thumbnailUrl = (path: string, modified: number, size: 'small' | 'large' = 'small') =>
  `/api/files/thumbnail?${at(path)}&size=${size}&modified=${modified}`

/** Uses XMLHttpRequest because fetch cannot report upload progress. */
export function upload(path: string, file: File, onprogress: (sentBytes: number) => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest()
    request.open('PUT', `/api/files/upload?${at(path)}`)
    request.upload.onprogress = (e) => onprogress(e.loaded)
    request.onerror = () => reject(new ApiError(0, 'The upload was interrupted.'))
    request.onload = () => {
      if (request.status < 300) return resolve()
      let message = `The phone answered with error ${request.status}.`
      try {
        message = JSON.parse(request.responseText).error
      } catch {
        // Not every failure has a JSON body.
      }
      reject(new ApiError(request.status, message))
    }
    request.send(file)
  })
}
