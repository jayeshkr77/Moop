import type { Entry } from '../../api/files.ts'

export const join = (folder: string, name: string) => `${folder.replace(/\/$/, '')}/${name}`

export const quote = (text: string) => `'${text.replaceAll("'", `'\\''`)}'`

const RUNNERS: Record<string, string> = { py: 'python', java: 'java', js: 'node', sh: 'bash' }

const extension = (name: string) => (name.includes('.') ? name.split('.').pop()!.toLowerCase() : '')

/** The shell command that runs a file, or null if it isn't a program we know. */
export function runCommand(name: string): string | null {
  const runner = RUNNERS[extension(name)]
  // This is typed into a terminal, where control characters would act as key presses.
  if (!runner || /[\x00-\x1f\x7f]/.test(name)) return null
  return `${runner} ${quote(name.startsWith('-') ? `./${name}` : name)}\n`
}

/** Shown by the browser itself. */
const IMAGES = new Set(['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'bmp', 'ico', 'svg'])
/** Photos only the phone can decode. */
const PHONE_IMAGES = new Set(['heic', 'heif', 'dng'])
const VIDEOS = new Set(['mp4', 'm4v', 'webm', 'mov', 'mkv', '3gp'])
const AUDIO = new Set(['mp3', 'm4a', 'ogg', 'opus', 'flac', 'wav'])
const NOT_TEXT = new Set([
  'zip', 'gz', 'xz', '7z', 'rar', 'tar', 'jar', 'apk', 'aac', 'amr', 'avi',
  'so', 'class', 'pyc', 'db', 'sqlite', 'ttf', 'otf', 'woff2', 'docx', 'xlsx', 'pptx',
])
const MAX_TEXT = 2 * 1024 * 1024

export type PreviewKind = 'image' | 'phone-image' | 'video' | 'audio' | 'pdf' | 'text'

/** How Moop shows a file, or null if it can't. */
export function previewKind(entry: Entry): PreviewKind | null {
  if (entry.kind === 'folder') return null
  const type = extension(entry.name)
  if (IMAGES.has(type)) return 'image'
  if (PHONE_IMAGES.has(type)) return 'phone-image'
  if (VIDEOS.has(type)) return 'video'
  if (AUDIO.has(type)) return 'audio'
  if (type === 'pdf') return 'pdf'
  return NOT_TEXT.has(type) || entry.size > MAX_TEXT ? null : 'text'
}

/** Whether the phone can draw a small picture of it. */
export function hasThumbnail(entry: Entry): boolean {
  const kind = previewKind(entry)
  return kind === 'phone-image' || kind === 'video' || (kind === 'image' && !/\.(svg|ico)$/i.test(entry.name))
}

/** Pictures and videos make up most of the folder, so showing them beats listing names. */
export function isGallery(entries: Entry[]): boolean {
  const files = entries.filter((e) => e.kind === 'file')
  return files.length > 0 && files.filter(hasThumbnail).length > files.length / 2
}

/** "a.txt" becomes "a (2).txt" if it is taken, like the phone does for copies. */
export function freeName(name: string, taken: ReadonlySet<string>): string {
  if (!taken.has(name)) return name
  const dot = name.lastIndexOf('.')
  const [stem, end] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, '']
  for (let n = 2; ; n++) {
    const candidate = `${stem} (${n})${end}`
    if (!taken.has(candidate)) return candidate
  }
}

/** Path segments from a place down to `folder`, each with its full path. */
export function breadcrumbs(place: { name: string; path: string }, folder: string) {
  const crumbs = [{ name: place.name, path: place.path }]
  for (const name of folder.slice(place.path.length).split('/').filter(Boolean)) {
    crumbs.push({ name, path: join(crumbs.at(-1)!.path, name) })
  }
  return crumbs
}

export function formatSize(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`
  const units = ['kB', 'MB', 'GB', 'TB']
  let value = bytes / 1000
  let unit = 0
  while (value >= 999.5 && unit < units.length - 1) {
    value /= 1000
    unit++
  }
  return `${value < 9.95 ? value.toFixed(1) : Math.round(value)} ${units[unit]}`
}

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' })
export const formatDate = (seconds: number) => dateFormat.format(seconds * 1000)

export type SortKey = 'name' | 'modified' | 'size'

const names = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

/** Folders first, whatever the order. */
export function sortEntries(entries: Entry[], key: SortKey, descending: boolean): Entry[] {
  const direction = descending ? -1 : 1
  return entries.toSorted((a, b) => {
    if (a.kind !== b.kind) return a.kind === 'folder' ? -1 : 1
    const order = key === 'name' ? 0 : a[key] - b[key]
    return direction * (order || names.compare(a.name, b.name))
  })
}
