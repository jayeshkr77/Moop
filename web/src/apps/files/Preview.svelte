<script lang="ts">
  import { ArrowLeft, ChevronLeft, ChevronRight, Download } from '@lucide/svelte'
  import { downloadUrl, thumbnailUrl, viewUrl, type Entry } from '../../api/files.ts'
  import { call } from '../../api/http.ts'
  import { formatDate, formatSize, previewKind } from './paths.ts'

  let { entry, path, onclose, onstep, onedit }: {
    entry: Entry
    path: string
    onclose: () => void
    /** Shows the next (1) or previous (-1) item in the folder. */
    onstep: (step: 1 | -1) => void
    onedit: () => void
  } = $props()

  const kind = $derived(previewKind(entry))
  // Without a PDF viewer, the browser would download the file instead of showing it.
  const showable = $derived(kind !== null && (kind !== 'pdf' || navigator.pdfViewerEnabled))
  let failed = $state.raw<string | null>(null)

  function onkeydown(event: KeyboardEvent) {
    // Inside a player or text, arrows already mean something.
    const free = event.target === event.currentTarget || (event.target as HTMLElement).tagName === 'BUTTON'
    if (event.key === 'Escape') onclose()
    else if (free && event.key === 'ArrowRight') onstep(1)
    else if (free && event.key === 'ArrowLeft') onstep(-1)
    else return
    event.preventDefault()
    event.stopPropagation()
  }
</script>

<!-- Media starts by itself because opening it was the request to play it. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_autoplay -->
<div class="preview" role="group" aria-label={entry.name} tabindex="-1" {onkeydown} {@attach (e) => e.focus()}>
  <header>
    <button class="bare" aria-label="Back to files" onclick={onclose}><ArrowLeft size={18} /></button>
    <strong>{entry.name}</strong>
    {#if kind === 'text'}<button class="edit" onclick={onedit}>Open in VS Code</button>{/if}
    <button class="bare" aria-label="Previous" onclick={() => onstep(-1)}><ChevronLeft size={19} /></button>
    <button class="bare" aria-label="Next" onclick={() => onstep(1)}><ChevronRight size={19} /></button>
    <a class="download" href={downloadUrl(path)} download aria-label="Download" title="Download"><Download size={17} /></a>
  </header>
  {#key path}
    {#if failed === path || !showable}
      <div class="unknown">
        <h2>Moop can't show this file</h2>
        <p>{formatSize(entry.size)}, changed {formatDate(entry.modified)}</p>
        <a href={downloadUrl(path)} download>Download it to this computer</a>
      </div>
    {:else if kind === 'pdf'}
      <iframe src={viewUrl(path)} title={entry.name}></iframe>
    {:else if kind === 'image' || kind === 'phone-image'}
      <div class="stage">
        <img src={kind === 'image' ? viewUrl(path) : thumbnailUrl(path, entry.modified, 'large')} alt={entry.name} onerror={() => (failed = path)} />
      </div>
    {:else if kind === 'video'}
      <!-- svelte-ignore a11y_media_has_caption, a11y_autoplay -->
      <div class="stage"><video src={viewUrl(path)} controls autoplay onerror={() => (failed = path)}></video></div>
    {:else if kind === 'audio'}
      <!-- svelte-ignore a11y_autoplay -->
      <div class="stage"><audio src={viewUrl(path)} controls autoplay onerror={() => (failed = path)}></audio></div>
    {:else}
      {#await call(viewUrl(path)).then((r) => r.text())}
        <p>Loading</p>
      {:then text}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <pre tabindex="0">{text}</pre>
      {:catch e}
        <p>{e.message}</p>
      {/await}
    {/if}
  {/key}
</div>

<style>
  .preview { position: absolute; inset: 0; display: grid; grid-template-rows: auto 1fr; background: var(--surface); outline: none; }
  header { display: flex; align-items: center; gap: 6px; padding: 6px 14px 6px 8px; border-bottom: 1px solid var(--line); }
  header button.bare { width: 30px; height: 30px; }
  .edit { padding: 3px 11px; }
  .download { display: grid; place-items: center; width: 30px; height: 30px; border-radius: var(--radius); color: inherit; }
  .download:hover { background: var(--hover); }
  iframe { width: 100%; height: 100%; border: 0; }
  .unknown { place-self: center; text-align: center; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .unknown p { padding: 4px 0 14px; }
  strong { flex: 1; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stage { display: grid; place-items: center; min-height: 0; background: light-dark(#e6e9e9, #0c0e0f); }
  img, video { max-width: 100%; max-height: 100%; min-height: 0; object-fit: contain; }
  audio { width: min(460px, 90%); }
  pre { margin: 0; padding: 12px 16px; overflow: auto; font: 13px/1.5 'Cascadia Mono', Consolas, ui-monospace, monospace; tab-size: 4; }
  p { padding: 16px; margin: 0; color: var(--muted); }
</style>
