import { downloadAllUrl } from '../api/files.ts'

const PATHS = 'application/x-moop-paths'

/**
 * Starts dragging files that are on the phone. Dropped on another folder in Moop they move;
 * dropped on the computer's desktop or a folder there, Chrome and Edge download them.
 */
export function startDrag(event: DragEvent, paths: string[], downloadName: string) {
  const data = event.dataTransfer!
  data.effectAllowed = 'copyMove'
  data.setData(PATHS, JSON.stringify(paths))
  // The name ends at the first colon.
  const name = downloadName.replaceAll(':', '_')
  data.setData('DownloadURL', `application/octet-stream:${name}:${new URL(downloadAllUrl(paths), location.href)}`)
}

/** Whether the dragged files are already on the phone. */
export const isFromMoop = (data: DataTransfer) => data.types.includes(PATHS)

/** Whether a drag carries files, either from Moop itself or from the computer. */
export const carriesFiles = (data: DataTransfer) => isFromMoop(data) || data.types.includes('Files')

/** The paths of files dragged from Moop itself, or null if they come from the computer. */
export function draggedPaths(data: DataTransfer): string[] | null {
  const paths = data.getData(PATHS)
  return paths ? JSON.parse(paths) : null
}
