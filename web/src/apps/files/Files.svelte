<script lang="ts">
  import { ArrowUp, FolderPlus, LayoutGrid, List, RotateCw, Upload } from '@lucide/svelte'
  import { downloadAllUrl, type Entry } from '../../api/files.ts'
  import type { AppProps } from '../../shell/registry.ts'
  import { wallpaper } from '../../shell/wallpaper.svelte.ts'
  import Confirm from '../../ui/Confirm.svelte'
  import Menu, { type MenuItem } from '../../ui/Menu.svelte'
  import { carriesFiles, draggedPaths } from '../../ui/drag.ts'
  import { droppedItems, type UploadItem } from '../../ui/dropped.ts'
  import { Explorer } from './explorer.svelte.ts'
  import FileList from './FileList.svelte'
  import Locked from './Locked.svelte'
  import { breadcrumbs, previewKind, runCommand } from './paths.ts'
  import Preview from './Preview.svelte'
  import Sidebar from './Sidebar.svelte'

  interface FilesRequest {
    folder?: string
    /** Dropped on the desktop, to be saved in the open folder. */
    items?: UploadItem[]
  }

  let { launch, active, request }: AppProps = $props()

  const explorer = new Explorer()
  let renaming = $state<string | null>(null)
  let deleting = $state.raw<Entry[] | null>(null)
  let previewing = $state.raw<Entry | null>(null)
  let menu = $state.raw<{ x: number; y: number; items: MenuItem[] } | null>(null)
  let dropping = $state(false)
  let picker: HTMLInputElement

  const started = explorer.start()

  $effect(() => {
    if (request) handle(request as FilesRequest)
  })

  async function handle({ folder, items }: FilesRequest) {
    await started
    if (folder) await explorer.open(folder)
    if (items) await explorer.upload(items)
  }

  function open(entry: Entry) {
    if (entry.kind === 'folder') explorer.open(explorer.path(entry))
    else previewing = entry
  }

  function step(by: 1 | -1) {
    const shown = explorer.visible.filter((e) => e.kind === 'file')
    const next = shown[shown.findIndex((e) => e.name === previewing?.name) + by]
    if (!next) return
    previewing = next
    explorer.pick(next)
  }

  function useAsWallpaper(entry: Entry, kind: 'image' | 'video') {
    wallpaper.set({ kind, path: explorer.path(entry), modified: entry.modified })
  }

  function download(entries: Entry[]) {
    const link = document.createElement('a')
    link.href = downloadAllUrl(entries.map(explorer.path))
    link.download = ''
    link.click()
  }

  const editorAt = (folder: string, file?: string) => launch('code', { folder, file })
  const terminalAt = (folder: string, input?: string) => launch('terminal', { folder, input })

  async function create(kind: Entry['kind']) {
    renaming = await explorer.create(kind)
  }

  function finishRename(entry: Entry, name: string | null) {
    renaming = null
    if (name) explorer.rename(entry, name)
  }

  function showMenu(event: MouseEvent, entry: Entry | null) {
    event.preventDefault()
    const items = entry ? entryMenu(entry, explorer.selection) : folderMenu()
    menu = { x: event.clientX, y: event.clientY, items }
  }

  function entryMenu(entry: Entry, selection: Entry[]): MenuItem[] {
    const single = selection.length === 1
    const kind = single ? previewKind(entry) : null
    const command = single && entry.kind === 'file' ? runCommand(entry.name) : null
    return [
      { label: 'Open', action: () => open(entry), disabled: !single },
      ...(kind === 'text' ? [{ label: 'Open in VS Code', action: () => editorAt(explorer.folder, explorer.path(entry)) }] : []),
      ...(single && entry.kind === 'folder' ? [{ label: 'Open in VS Code', action: () => editorAt(explorer.path(entry)) }] : []),
      ...(command ? [{ label: 'Run in terminal', action: () => terminalAt(explorer.folder, command) }] : []),
      ...(single && entry.kind === 'folder' ? [{ label: 'Open terminal here', action: () => terminalAt(explorer.path(entry)) }] : []),
      ...(kind === 'image' || kind === 'phone-image' ? [{ label: 'Set as wallpaper', action: () => useAsWallpaper(entry, 'image') }] : []),
      ...(kind === 'video' ? [{ label: 'Set as wallpaper', action: () => useAsWallpaper(entry, 'video') }] : []),
      { label: 'Download', action: () => download(selection) },
      { label: 'Cut', action: () => explorer.hold('move'), separated: true },
      { label: 'Copy', action: () => explorer.hold('copy') },
      { label: 'Rename', action: () => (renaming = entry.name), disabled: !single },
      { label: 'Delete', action: () => (deleting = selection), danger: true, separated: true },
    ]
  }

  const folderMenu = (): MenuItem[] => [
    { label: 'New folder', action: () => create('folder') },
    { label: 'New file', action: () => create('file') },
    { label: 'Paste', action: () => explorer.paste(), disabled: !explorer.clipboard },
    { label: 'Open in VS Code', action: () => editorAt(explorer.folder), separated: true },
    { label: 'Open terminal here', action: () => terminalAt(explorer.folder) },
    { label: explorer.showHidden ? 'Hide hidden files' : 'Show hidden files', action: () => (explorer.showHidden = !explorer.showHidden) },
  ]

  function onkeydown(event: KeyboardEvent) {
    if (renaming !== null || previewing || deleting) return
    const { selection } = explorer
    const key = event.ctrlKey || event.metaKey ? `ctrl+${event.key.toLowerCase()}` : event.key
    if (key === 'ctrl+a') explorer.select(explorer.visible.map((e) => e.name))
    else if (key === 'ctrl+c') explorer.hold('copy')
    else if (key === 'ctrl+x') explorer.hold('move')
    else if (key === 'F2' && selection.length === 1) renaming = selection[0]!.name
    else if (key === 'Delete' && selection.length) deleting = selection
    else return
    event.preventDefault()
  }

  /** Files copied on the computer win over ones cut or copied here earlier. */
  function onpaste(event: ClipboardEvent) {
    if (renaming !== null || previewing || deleting) return
    event.preventDefault()
    const files = [...(event.clipboardData?.files ?? [])]
    if (files.length) explorer.upload(files.map((file) => ({ path: file.name, file })))
    else explorer.paste()
  }

  function ondragover(event: DragEvent) {
    if (event.defaultPrevented || explorer.locked || !carriesFiles(event.dataTransfer!)) return
    event.preventDefault()
    dropping = true
  }

  function ondrop(event: DragEvent) {
    dropping = false
    if (explorer.locked) return
    event.preventDefault()
    receive(event, explorer.folder)
  }

  /** From the computer: upload. From Moop: move, or copy with Ctrl held. */
  async function receive(event: DragEvent, folder: string) {
    dropping = false
    const data = event.dataTransfer!
    const paths = draggedPaths(data)
    if (!paths) return explorer.upload(await droppedItems(data), folder)
    if (event.ctrlKey) return explorer.copyInto(paths, folder)
    const elsewhere = paths.filter((p) => p.slice(0, p.lastIndexOf('/')) !== folder)
    if (elsewhere.length) await explorer.moveInto(elsewhere, folder)
  }

  function onpick() {
    explorer.upload([...picker.files!].map((file) => ({ path: file.name, file })))
    picker.value = ''
  }

  const question = (entries: Entry[]) =>
    `Delete ${entries.length === 1 ? `"${entries[0]!.name}"` : `${entries.length} items`} permanently? This can't be undone.`
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class={['files', { dropping }]}
  {onkeydown}
  {onpaste}
  {ondrop}
  {ondragover}
  ondragleave={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node)) dropping = false }}
>
  <Sidebar folder={explorer.folder} onopen={(folder) => { previewing = null; explorer.open(folder) }} ondropinto={receive} />
  <div class="bar">
    <button class="bare" aria-label="Up" title="Up" disabled={explorer.folder === explorer.root?.path} onclick={() => explorer.up()}><ArrowUp size={18} /></button>
    <button class="bare" aria-label="Refresh" title="Refresh" onclick={explorer.refresh}><RotateCw size={16} /></button>
    <ol>
      {#if explorer.root}
        {#each breadcrumbs(explorer.root, explorer.folder) as crumb (crumb.path)}
          <li><button class="bare" onclick={() => explorer.open(crumb.path)}>{crumb.name}</button></li>
        {/each}
      {/if}
    </ol>
    <button
      class="bare"
      aria-label={explorer.view === 'grid' ? 'Show as list' : 'Show as pictures'}
      title={explorer.view === 'grid' ? 'Show as list' : 'Show as pictures'}
      onclick={() => (explorer.chosenView = explorer.view === 'grid' ? 'list' : 'grid')}
    >{#if explorer.view === 'grid'}<List size={17} />{:else}<LayoutGrid size={16} />{/if}</button>
    <button class="bare tool" disabled={explorer.locked} onclick={() => create('folder')}><FolderPlus size={17} />New folder</button>
    <button class="bare tool" disabled={explorer.locked} onclick={() => picker.click()}><Upload size={17} />Upload</button>
    <input bind:this={picker} type="file" multiple hidden onchange={onpick} />
  </div>
  {#if explorer.locked}
    <Locked onunlocked={explorer.refresh} />
  {:else}
    <FileList {explorer} active={active && !previewing} {renaming} onopen={open} onrename={finishRename} onmenu={showMenu} ondropinto={receive} />
  {/if}
  <footer role="status">
    {#if explorer.problem}<span class="problem">{explorer.problem}</span>
    {:else if explorer.progress}{explorer.progress}
    {:else if explorer.selection.length}{explorer.selection.length} selected
    {:else}{explorer.visible.length} {explorer.visible.length === 1 ? 'item' : 'items'}{/if}
  </footer>
  {#if previewing}<Preview entry={previewing} path={explorer.path(previewing)} onclose={() => (previewing = null)} onstep={step} onedit={() => editorAt(explorer.folder, explorer.path(previewing!))} />{/if}
</div>

{#if menu}{#key menu}<Menu {...menu} onclose={() => (menu = null)} />{/key}{/if}
{#if deleting}
  <Confirm message={question(deleting)} action="Delete" onconfirm={() => deleting && explorer.remove(deleting)} onclose={() => (deleting = null)} />
{/if}

<style>
  .files { position: relative; height: 100%; display: grid; grid-template: auto 1fr auto / 176px 1fr; }
  /* A preview stays solid, because the list is behind it. */
  .files > :global(:not(nav, .preview)) { background-color: var(--page); }
  .dropping { outline: 2px solid var(--accent); outline-offset: -2px; }
  .files > :global(nav) { grid-row: 1 / 4; }
  .bar { display: flex; align-items: center; gap: 2px; padding: 6px 10px 6px 8px; min-width: 0; }
  .bar > button { height: 30px; min-width: 30px; }
  .bar button:disabled { opacity: 0.4; }
  .bar .tool { display: flex; align-items: center; gap: 6px; padding: 0 9px; white-space: nowrap; }
  ol { flex: 1; display: flex; list-style: none; margin: 0 6px; padding: 0; min-width: 0; overflow: hidden; }
  li { display: flex; align-items: center; min-width: 0; }
  li + li::before { content: '/'; color: var(--muted); }
  li button { padding: 3px 6px; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li:last-child button { font-weight: 600; }
  footer { padding: 4px 14px; border-top: 1px solid var(--line); color: var(--muted); min-height: 29px; }
  .problem { color: var(--danger); }
</style>
