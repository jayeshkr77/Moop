<script lang="ts">
  import { thumbnailUrl, viewUrl } from '../api/files.ts'
  import { notifications } from './notifications.svelte.ts'
  import { wallpaper } from './wallpaper.svelte.ts'

  /** `covered`: nothing of it can be seen, so a video needn't play. */
  let { covered = false }: { covered?: boolean } = $props()

  const current = $derived(wallpaper.current)
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches
  let hidden = $state(document.hidden)

  function missing() {
    notifications.notify('Wallpaper not available', 'The file was moved or this browser can\'t show it.')
    wallpaper.reset()
  }

  /** The phone's own scaled copy is much lighter than a full camera photo. */
  function fallBackToOriginal(event: Event, path: string) {
    const image = event.currentTarget as HTMLImageElement
    if (image.dataset.original) return missing()
    image.dataset.original = 'yes'
    image.src = viewUrl(path)
  }

  const playback = (paused: boolean) => (video: HTMLVideoElement) => {
    // Browsers only start videos by themselves when they are silent.
    video.muted = true
    if (paused) video.pause()
    else video.play().catch(() => {})
  }
</script>

<svelte:document onvisibilitychange={() => (hidden = document.hidden)} />

<div class="wallpaper" aria-hidden="true" style={current.kind === 'color' ? `background:${current.value}` : ''}>
  {#if current.kind === 'built-in'}
    <img src="/wallpapers/{current.name}.svg" alt="" />
  {:else if current.kind === 'image'}
    {#key current.path}
      <img src={thumbnailUrl(current.path, current.modified, 'large')} alt="" onerror={(e) => fallBackToOriginal(e, current.path)} />
    {/key}
  {:else if current.kind === 'video'}
    <!-- svelte-ignore a11y_media_has_caption -->
    <video src={viewUrl(current.path)} loop playsinline preload="auto" onerror={missing} {@attach playback(covered || hidden || reducedMotion)}></video>
  {/if}
</div>

<style>
  .wallpaper { position: absolute; inset: 0; background: var(--desk); }
  img, video { width: 100%; height: 100%; object-fit: cover; display: block; }
</style>
