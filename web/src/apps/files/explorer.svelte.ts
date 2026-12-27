import * as api from '../../api/files.ts'
import type { Entry } from '../../api/files.ts'
import { placeList } from '../../api/places.svelte.ts'
import { notifications } from '../../shell/notifications.svelte.ts'
import type { UploadItem } from '../../ui/dropped.ts'
import { freeName, isGallery, join, sortEntries, type SortKey } from './paths.ts'

interface Clipboard {
  paths: string[]
  mode: 'copy' | 'move'
}

const folderName = (path: string) => placeList.all.find((p) => p.path === path)?.name ?? path.split('/').pop()

/** The state behind a Files window: where it is, what is there and what is selected. */
export class Explorer {
  folder = $state('')
  entries = $state.raw<Entry[]>([])
  selected = $state.raw<ReadonlySet<string>>(new Set())
  /** The entry keyboard movement continues from. */
  cursor = $state<string | null>(null)
  sort = $state.raw<{ key: SortKey; descending: boolean }>({ key: 'name', descending: false })
  showHidden = $state(false)
  loading = $state(false)
  problem = $state('')
  clipboard = $state.raw<Clipboard | null>(null)
  progress = $state('')
  /** Null until chosen, which leaves it to the folder's contents. */
  chosenView = $state<'list' | 'grid' | null>(null)

  visible = $derived(
    sortEntries(
      this.showHidden ? this.entries : this.entries.filter((e) => !e.name.startsWith('.')),
      this.sort.key,
      this.sort.descending,
    ),
  )
  view = $derived(this.chosenView ?? (isGallery(this.visible) ? 'grid' : 'list'))
  /** The outermost place holding this folder. Places like Camera are inside Phone storage. */
  root = $derived(
    placeList.all
      .filter((p) => this.folder === p.path || this.folder.startsWith(`${p.path}/`))
      .toSorted((a, b) => a.path.length - b.path.length)[0] ?? null,
  )
  /** The phone's owner has not allowed access to this place. */
  locked = $derived(placeList.all.some((p) => p.path === this.folder && !p.readable))
  selection = $derived(this.visible.filter((e) => this.selected.has(e.name)))
  #requestNumber = 0

  async start() {
    await this.attempt(async () => {
      await placeList.refresh()
      if (placeList.home) await this.open(placeList.home.path)
    })
  }

  async open(folder: string) {
    const number = ++this.#requestNumber
    if (placeList.all.some((p) => p.path === folder && !p.readable)) {
      this.folder = folder
      this.entries = []
      this.problem = ''
      this.loading = false
      return
    }
    this.loading = true
    try {
      const entries = await api.list(folder)
      // A slower, older request must not replace what was opened since.
      if (number !== this.#requestNumber) return
      if (folder !== this.folder) {
        this.select([])
        this.cursor = null
      }
      this.folder = folder
      this.entries = entries
      this.problem = ''
    } catch (e) {
      if (number === this.#requestNumber) this.problem = (e as Error).message
    } finally {
      if (number === this.#requestNumber) this.loading = false
    }
  }

  up() {
    if (this.root && this.folder !== this.root.path) this.open(this.folder.slice(0, this.folder.lastIndexOf('/')))
  }

  refresh = () => this.open(this.folder)

  path = (entry: Entry) => join(this.folder, entry.name)

  select(names: Iterable<string>) {
    this.selected = new Set(names)
  }

  /** Applies a click: plain selects one, Ctrl toggles, Shift extends from the cursor. */
  pick(entry: Entry, { toggle = false, extend = false } = {}) {
    if (extend && this.cursor !== null) {
      const index = (name: string) => this.visible.findIndex((e) => e.name === name)
      const [from, to] = [index(this.cursor), index(entry.name)].sort((a, b) => a - b) as [number, number]
      this.select(this.visible.slice(Math.max(0, from), to + 1).map((e) => e.name))
      return
    }
    if (toggle) {
      const names = new Set(this.selected)
      if (!names.delete(entry.name)) names.add(entry.name)
      this.select(names)
    } else {
      this.select([entry.name])
    }
    this.cursor = entry.name
  }

  sortBy(key: SortKey) {
    this.sort = { key, descending: this.sort.key === key && !this.sort.descending }
  }

  hold(mode: Clipboard['mode']) {
    if (this.selection.length) this.clipboard = { mode, paths: this.selection.map(this.path) }
  }

  async paste() {
    const held = this.clipboard
    if (!held) return
    if (held.mode === 'move') this.clipboard = null
    await this.change(() => (held.mode === 'move' ? api.move : api.copy)(held.paths, this.folder))
  }

  remove = (entries: Entry[]) => this.change(() => api.remove(entries.map(this.path)))

  rename = (entry: Entry, name: string) =>
    this.change(async () => {
      await api.rename(this.path(entry), name)
      this.select([name])
    })

  /** Creates an item under the first free name and returns it, ready to be renamed. */
  async create(kind: Entry['kind']): Promise<string | null> {
    const taken = new Set(this.entries.map((e) => e.name))
    const name = freeName(kind === 'folder' ? 'New folder' : 'New file.txt', taken)
    const path = join(this.folder, name)
    const done = await this.change(() => (kind === 'folder' ? api.createFolder : api.createFile)(path))
    if (done) this.select([name])
    return done ? name : null
  }

  /** Moves items that are already on the phone. */
  moveInto = (paths: string[], folder: string) => this.change(() => api.move(paths, folder))

  copyInto = (paths: string[], folder: string) => this.change(() => api.copy(paths, folder))

  /** Sends files from the computer. Names already in use get a number instead of overwriting. */
  async upload(items: UploadItem[], folder = this.folder) {
    if (items.length === 0) return
    const total = items.reduce((sum, i) => sum + (i.file?.size ?? 0), 0)
    const what = items.length === 1 ? items[0]!.path : `${items.length} items`
    let sent = 0
    const show = (now: number) => {
      this.progress = `Uploading ${what}, ${total ? Math.floor((100 * now) / total) : 100}%`
    }
    const done = await this.change(async () => {
      const taken = new Set((await api.list(folder)).map((e) => e.name))
      const renamed = new Map<string, string>()
      for (const { path, file } of items) {
        const [top = '', ...rest] = path.split('/')
        if (rest.length === 0) {
          renamed.set(top, freeName(top, taken))
          taken.add(renamed.get(top)!)
        }
        const target = [folder.replace(/\/$/, ''), renamed.get(top) ?? top, ...rest].join('/')
        show(sent)
        if (file) await api.upload(target, file, (loaded) => show(sent + loaded))
        else await api.createFolder(target)
        sent += file?.size ?? 0
      }
    })
    this.progress = ''
    if (done) notifications.notify('Upload finished', `${what} ${items.length === 1 ? 'is' : 'are'} now in ${folderName(folder)} on the phone.`)
    else notifications.notify("Upload didn't finish", this.problem)
  }

  /** Runs a change and shows the result, including a partial one if it failed midway. */
  private async change(work: () => Promise<unknown>): Promise<boolean> {
    const done = await this.attempt(work)
    const problem = this.problem
    await this.refresh()
    if (!done) this.problem = problem
    return done
  }

  private async attempt(work: () => Promise<unknown>): Promise<boolean> {
    this.problem = ''
    try {
      await work()
      return true
    } catch (e) {
      this.problem = (e as Error).message
      return false
    }
  }
}
