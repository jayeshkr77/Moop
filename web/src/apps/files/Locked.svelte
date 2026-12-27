<script lang="ts">
  import { placeList } from '../../api/places.svelte.ts'

  let { onunlocked }: { onunlocked: () => void } = $props()

  const CHECK_MS = 2000

  $effect(() => {
    const timer = setInterval(async () => {
      await placeList.refresh().catch(() => {})
      if (!placeList.storageLocked) onunlocked()
    }, CHECK_MS)
    return () => clearInterval(timer)
  })
</script>

<div role="status">
  <h2>Allow access on your phone</h2>
  <p>Open Moop on the phone and tap <strong>Allow access</strong>. Your photos, videos and downloads will appear here right away.</p>
</div>

<style>
  div { place-self: center; max-width: 38ch; padding: 20px; text-align: center; }
  h2 { font-size: 17px; font-weight: 600; margin: 0 0 6px; }
  p { margin: 0; color: var(--muted); }
  strong { color: var(--text); font-weight: 600; }
</style>
