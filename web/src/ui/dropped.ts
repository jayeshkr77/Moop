export interface UploadItem {
  /** Relative to the folder being uploaded into. */
  path: string
  /** Null for a folder, which always comes before its contents. */
  file: File | null
}

/** Lists everything in a drop, including the contents of dropped folders. */
export async function droppedItems(data: DataTransfer): Promise<UploadItem[]> {
  // Entries must be taken before the first await; the browser clears them afterwards.
  const entries = [...data.items].map((i) => i.webkitGetAsEntry()).filter((e) => e !== null)
  const items: UploadItem[] = []
  for (const entry of entries) await collect(entry, '', items)
  return items
}

async function collect(entry: FileSystemEntry, parent: string, items: UploadItem[]) {
  const path = parent + entry.name
  if (entry.isFile) {
    const file = await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject))
    items.push({ path, file })
    return
  }
  items.push({ path, file: null })
  const reader = (entry as FileSystemDirectoryEntry).createReader()
  // Each call returns a batch of up to 100 until an empty one marks the end.
  for (;;) {
    const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject))
    if (batch.length === 0) return
    for (const child of batch) await collect(child, `${path}/`, items)
  }
}
