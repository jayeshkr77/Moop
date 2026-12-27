<script lang="ts">
  import { File, FileText, Image, Music, Play, Video } from '@lucide/svelte'
  import { thumbnailUrl, type Entry } from '../../api/files.ts'
  import FolderIcon from '../../ui/icons/FolderIcon.svelte'
  import { hasThumbnail, previewKind, runCommand } from './paths.ts'

  let { entry, path, large }: { entry: Entry; path: string; large: boolean } = $props()

  /** Rows flying past while scrolling shouldn't each cost the phone a picture. */
  const SETTLE_MS = 90
  let settled = $state(false)
  let failed = $state(false)
  const kind = $derived(previewKind(entry))
  const picture = $derived(large && settled && !failed && hasThumbnail(entry))

  $effect(() => {
    const timer = setTimeout(() => (settled = true), SETTLE_MS)
    return () => clearTimeout(timer)
  })

  const Icon = $derived.by(() => {
    if (kind === 'image' || kind === 'phone-image') return Image
    if (kind === 'video') return Video
    if (kind === 'audio') return Music
    return kind === 'text' || kind === 'pdf' || runCommand(entry.name) ? FileText : File
  })
</script>

{#if picture}
  <span class="picture">
    <img src={thumbnailUrl(path, entry.modified)} alt="" draggable="false" onerror={() => (failed = true)} />
    {#if kind === 'video'}<i><Play size={13} fill="currentColor" /></i>{/if}
  </span>
{:else}
  <span class="icon">
    {#if entry.kind === 'folder'}<FolderIcon size={large ? 58 : 20} />
    {:else}<Icon size={large ? 46 : 18} strokeWidth={large ? 1.2 : 1.6} />{/if}
  </span>
{/if}

<style>
  .icon { display: grid; place-items: center; flex: none; color: var(--muted); }
  .picture { position: relative; display: grid; place-items: center; width: 100%; height: 100%; min-height: 0; }
  img { max-width: 100%; max-height: 100%; min-height: 0; border-radius: 4px; box-shadow: 0 1px 3px rgb(0 0 0 / 0.25); }
  i { position: absolute; width: 28px; height: 28px; display: grid; place-items: center; border-radius: 50%; color: #fff; background: rgb(0 0 0 / 0.55); }
</style>
