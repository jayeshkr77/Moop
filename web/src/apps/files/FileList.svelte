<script lang="ts">
  import type { Entry } from '../../api/files.ts'
  import { carriesFiles, isFromMoop, startDrag } from '../../ui/drag.ts'
  import EntryIcon from './EntryIcon.svelte'
  import type { Explorer } from './explorer.svelte.ts'
  import { formatDate, formatSize, type SortKey } from './paths.ts'

  let { explorer, active, renaming, onopen, onrename, onmenu, ondropinto }: {
    explorer: Explorer
    active: boolean
    renaming: string | null
    onopen: (entry: Entry) => void
    /** Null cancels. */
    onrename: (entry: Entry, name: string | null) => void
    onmenu: (event: MouseEvent, entry: Entry | null) => void
    ondropinto: (event: DragEvent, folder: string) => void
  } = $props()

  const LIST_ROW = 32
  const TILE = { w: 132, h: 134 }
  const MARGIN = 6
  const COLUMNS: [SortKey, string][] = [['name', 'Name'], ['modified', 'Modified'], ['size', 'Size']]

  let list: HTMLElement
  let scrollTop = $state(0)
  let height = $state(600)
  let width = $state(600)
  let target = $state<string | null>(null)
  const grid = $derived(explorer.view === 'grid')
  const columns = $derived(grid ? Math.max(1, Math.floor((width - 16) / TILE.w)) : 1)
  const rowHeight = $derived(grid ? TILE.h : LIST_ROW)
  // Only rows near the visible part exist, so a folder with thousands of files stays quick.
  const first = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - MARGIN))
  const last = $derived(Math.ceil((scrollTop + height) / rowHeight) + MARGIN)
  const shown = $derived(explorer.visible.slice(first * columns, last * columns))

  $effect(() => {
    void explorer.folder
    void explorer.view
    list.scrollTop = 0
  })

  $effect(() => {
    // Something else in this window may have been clicked, such as a name being edited.
    if (active && !list.closest('section')?.contains(document.activeElement)) list.focus({ preventScroll: true })
  })

  function moveTo(index: number, extend: boolean) {
    const entry = explorer.visible[Math.max(0, Math.min(index, explorer.visible.length - 1))]
    if (!entry) return
    const anchor = explorer.cursor
    explorer.pick(entry, { extend })
    if (extend) explorer.cursor = anchor
    const top = Math.floor(explorer.visible.indexOf(entry) / columns) * rowHeight
    if (top < list.scrollTop) list.scrollTop = top
    else if (top + rowHeight > list.scrollTop + list.clientHeight) list.scrollTop = top + rowHeight - list.clientHeight
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.target !== list || event.altKey) return
    const lastSelected = explorer.visible.findLastIndex((e) => explorer.selected.has(e.name))
    const firstSelected = explorer.visible.findIndex((e) => explorer.selected.has(e.name))
    const forward = (step: number) => moveTo(lastSelected === -1 ? 0 : lastSelected + step, event.shiftKey)
    const back = (step: number) => moveTo(Math.max(firstSelected - step, 0), event.shiftKey)
    if (event.key === 'ArrowDown') forward(columns)
    else if (event.key === 'ArrowUp') back(columns)
    else if (grid && event.key === 'ArrowRight') forward(1)
    else if (grid && event.key === 'ArrowLeft') back(1)
    else if (event.key === 'Home') moveTo(0, event.shiftKey)
    else if (event.key === 'End') moveTo(explorer.visible.length - 1, event.shiftKey)
    else if (event.key === 'Enter' && explorer.selection.length === 1) onopen(explorer.selection[0]!)
    else if (event.key === 'Backspace') explorer.up()
    else if (event.key === 'Escape') explorer.select([])
    else return
    event.preventDefault()
    event.stopPropagation()
  }

  function ondragstart(event: DragEvent, entry: Entry) {
    if (!explorer.selected.has(entry.name)) explorer.pick(entry)
    const { selection } = explorer
    const single = selection.length === 1 ? entry : null
    const name = single?.kind === 'file' ? single.name : `${single?.name ?? explorer.folder.split('/').pop()}.zip`
    startDrag(event, selection.map(explorer.path), name)
  }

  /** Folders accept what is dropped on them. Everything else falls through to the open folder. */
  const dropTarget = (event: DragEvent, entry: Entry) =>
    // The selection is what Moop drags, and a folder can't go into itself.
    entry.kind === 'folder' && !(isFromMoop(event.dataTransfer!) && explorer.selected.has(entry.name))

  function ondragover(event: DragEvent, entry: Entry) {
    if (!dropTarget(event, entry) || !carriesFiles(event.dataTransfer!)) return
    event.preventDefault()
    target = entry.name
  }

  function ondrop(event: DragEvent, entry: Entry) {
    target = null
    if (!dropTarget(event, entry)) return
    event.preventDefault()
    event.stopPropagation()
    ondropinto(event, explorer.path(entry))
  }

  function nameField(entry: Entry) {
    return (input: HTMLInputElement) => {
      let finished = false
      const finish = (name: string | null) => {
        if (finished) return
        finished = true
        onrename(entry, name && name !== entry.name ? name : null)
        list.focus()
      }
      const dot = entry.kind === 'file' ? entry.name.lastIndexOf('.') : -1
      input.focus()
      input.setSelectionRange(0, dot > 0 ? dot : entry.name.length)
      input.onblur = () => finish(input.value.trim())
      input.onkeydown = (event) => {
        event.stopPropagation()
        if (event.key === 'Enter') finish(input.value.trim())
        if (event.key === 'Escape') finish(null)
      }
    }
  }
</script>

<div class="table">
  {#if !grid}
    <div class="row head">
      {#each COLUMNS as [key, label] (key)}
        <button class="bare" onclick={() => explorer.sortBy(key)}>
          {label}{explorer.sort.key === key ? (explorer.sort.descending ? ' ↓' : ' ↑') : ''}
        </button>
      {/each}
    </div>
  {/if}
  <div
    class="list"
    bind:this={list}
    bind:clientHeight={height}
    bind:clientWidth={width}
    onscroll={() => (scrollTop = list.scrollTop)}
    {onkeydown}
    onpointerdown={(e) => { if (e.target === list || e.target === list.firstElementChild) explorer.select([]) }}
    oncontextmenu={(e) => onmenu(e, null)}
    role="listbox"
    aria-label="Files"
    aria-multiselectable="true"
    tabindex="0"
  >
    <div
      class={{ tiles: grid }}
      style="height:{Math.ceil(explorer.visible.length / columns) * rowHeight}px;padding-top:{first * rowHeight}px;--columns:{columns}"
    >
      {#each shown as entry (entry.name)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div
          class={[grid ? 'tile' : 'row', { selected: explorer.selected.has(entry.name), target: target === entry.name }]}
          role="option"
          tabindex="-1"
          title={grid ? entry.name : undefined}
          aria-selected={explorer.selected.has(entry.name)}
          draggable={renaming !== entry.name}
          ondragstart={(e) => ondragstart(e, entry)}
          ondragover={(e) => ondragover(e, entry)}
          ondragleave={() => (target = null)}
          ondrop={(e) => ondrop(e, entry)}
          onclick={(e) => explorer.pick(entry, { toggle: e.ctrlKey || e.metaKey, extend: e.shiftKey })}
          ondblclick={() => onopen(entry)}
          oncontextmenu={(e) => {
            e.stopPropagation()
            if (!explorer.selected.has(entry.name)) explorer.pick(entry)
            onmenu(e, entry)
          }}
        >
          <span class="name">
            <span class="picture"><EntryIcon {entry} path={explorer.path(entry)} large={grid} /></span>
            {#if renaming === entry.name}
              <input value={entry.name} aria-label="New name" {@attach nameField(entry)} />
            {:else}
              <span class="text">{entry.name}</span>
            {/if}
          </span>
          {#if !grid}
            <span class="muted">{formatDate(entry.modified)}</span>
            <span class="muted size">{entry.kind === 'file' ? formatSize(entry.size) : ''}</span>
          {/if}
        </div>
      {/each}
    </div>
    {#if explorer.visible.length === 0 && !explorer.loading && !explorer.problem}
      <p>This folder is empty. Drop files here to upload them.</p>
    {/if}
  </div>
</div>

<style>
  .table { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .row { display: grid; grid-template-columns: minmax(120px, 1fr) minmax(0, 180px) 80px; align-items: center; gap: 12px; height: 32px; padding: 0 14px; }
  .head { border-bottom: 1px solid var(--line); color: var(--muted); }
  .head button { justify-self: start; padding: 2px 6px; margin-left: -6px; }
  .head button:last-child { justify-self: end; margin: 0 -6px 0 0; }
  .list { flex: 1; min-height: 0; overflow: auto; position: relative; user-select: none; }
  /* The highlighted item shows where the keyboard is. */
  .list:focus-visible { outline: none; }
  .list .row:hover { background: var(--glass-hover); }
  .list .row.selected { background: color-mix(in srgb, var(--accent) 22%, transparent); }
  .name { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .tiles { display: grid; grid-template-columns: repeat(var(--columns), 1fr); grid-auto-rows: 134px; align-content: start; margin: 0 8px; }
  .tile { padding: 6px; margin: 2px; border-radius: var(--radius); min-width: 0; }
  .tile:hover { background: var(--glass-hover); }
  .tile.selected { background: color-mix(in srgb, var(--accent) 22%, transparent); }
  .tile .name { flex-direction: column; gap: 5px; height: 100%; }
  .tile .picture { flex: 1; min-height: 0; width: 100%; display: grid; place-items: center; }
  .tile .text { max-width: 100%; font-size: 12.5px; }
  .tile input { flex: none; width: 100%; font-size: 12.5px; }
  .target { box-shadow: inset 0 0 0 2px var(--accent); }
  .text, .muted { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .muted { color: var(--muted); }
  .size { text-align: right; font-variant-numeric: tabular-nums; }
  input { font: inherit; flex: 1; min-width: 0; padding: 1px 5px; color: var(--text); background: var(--surface); border: 1px solid var(--accent); border-radius: 3px; }
  p { position: absolute; inset: 24px 0 auto; margin: 0; text-align: center; color: var(--muted); pointer-events: none; }
</style>
