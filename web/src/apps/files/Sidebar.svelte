<script lang="ts">
  import { Camera, Download, FileText, House, Image, Music, Smartphone, SquareDashed, Video } from '@lucide/svelte'
  import type { Place } from '../../api/files.ts'
  import { placeList } from '../../api/places.svelte.ts'
  import { carriesFiles } from '../../ui/drag.ts'

  let { folder, onopen, ondropinto }: {
    folder: string
    onopen: (folder: string) => void
    ondropinto: (event: DragEvent, folder: string) => void
  } = $props()

  const icons: Record<Place['kind'], typeof House> = {
    home: House, storage: Smartphone, camera: Camera, screenshots: SquareDashed, pictures: Image,
    videos: Video, downloads: Download, documents: FileText, music: Music,
  }
  let target = $state<string | null>(null)
  // Phone storage stays listed while locked, because opening it explains how to unlock it.
  const places = $derived(placeList.all
    .filter((p) => p.readable || p.kind === 'storage')
    .map((place) => ({ place, Icon: icons[place.kind] })))

  function ondragover(event: DragEvent, place: Place) {
    if (!place.readable || !carriesFiles(event.dataTransfer!)) return
    event.preventDefault()
    target = place.path
  }

  function ondrop(event: DragEvent, place: Place) {
    target = null
    if (!place.readable) return
    event.preventDefault()
    event.stopPropagation()
    ondropinto(event, place.path)
  }
</script>

<nav class="sidebar" aria-label="Places">
  {#each places as { place, Icon } (place.path)}
    <button
      class={['bare', { here: place.path === folder, target: target === place.path }]}
      onclick={() => onopen(place.path)}
      ondragover={(e) => ondragover(e, place)}
      ondragleave={() => (target = null)}
      ondrop={(e) => ondrop(e, place)}
    ><Icon size={17} strokeWidth={1.7} />{place.name}</button>
  {/each}
</nav>

<style>
  .target { box-shadow: inset 0 0 0 2px var(--accent); }
</style>
