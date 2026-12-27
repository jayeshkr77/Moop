<script lang="ts">
  import * as files from '../../api/files.ts'
  import { placeList } from '../../api/places.svelte.ts'
  import type { AppProps } from '../../shell/registry.ts'
  import { BUILT_IN, COLORS, wallpaper } from '../../shell/wallpaper.svelte.ts'
  import { freeName, join } from '../files/paths.ts'

  let { launch }: { launch: AppProps['launch'] } = $props()

  const current = $derived(wallpaper.current)
  const custom = $derived(current.kind === 'color' && !COLORS.includes(current.value) ? current.value : null)
  let picker: HTMLInputElement
  let progress = $state('')
  let problem = $state('')

  /** Kept on the phone, so it doesn't depend on this computer. */
  async function upload() {
    const file = picker.files?.[0]
    picker.value = ''
    const home = placeList.home
    if (!file || !home) return
    problem = ''
    try {
      const folder = join(home.path, 'Wallpapers')
      const inHome = await files.list(home.path)
      if (!inHome.some((e) => e.name === 'Wallpapers')) await files.createFolder(folder)
      const taken = new Set((await files.list(folder)).map((e) => e.name))
      const path = join(folder, freeName(file.name, taken))
      await files.upload(path, file, (sent) => (progress = `Uploading, ${Math.floor((100 * sent) / file.size)}%`))
      wallpaper.set({ kind: file.type.startsWith('video/') ? 'video' : 'image', path, modified: Math.floor(Date.now() / 1000) })
    } catch (e) {
      problem = (e as Error).message
    }
    progress = ''
  }

  const browse = () => {
    const camera = placeList.all.find((p) => p.kind === 'camera' && p.readable)
    launch('files', { folder: (camera ?? placeList.all.find((p) => p.kind === 'storage'))?.path })
  }
</script>

<div class="pictures">
  {#each BUILT_IN as name (name)}
    <button
      class="picture"
      aria-label="{name} wallpaper"
      aria-pressed={current.kind === 'built-in' && current.name === name}
      onclick={() => wallpaper.set({ kind: 'built-in', name })}
    ><img src="/wallpapers/{name}.svg" alt="" /></button>
  {/each}
</div>
<div class="colors">
  {#each COLORS as value (value)}
    <button
      class="color"
      style="background:{value}"
      aria-label="Colour {value}"
      aria-pressed={current.kind === 'color' && current.value === value}
      onclick={() => wallpaper.set({ kind: 'color', value })}
    ></button>
  {/each}
  <label class={{ chosen: custom }}>
    <input type="color" value={custom ?? '#507a8a'} oninput={(e) => wallpaper.set({ kind: 'color', value: e.currentTarget.value })} />
    Other colour
  </label>
</div>
<div class="own">
  <button onclick={() => picker.click()} disabled={!!progress}>Photo or video from this computer</button>
  <button onclick={browse}>From the phone</button>
  <input bind:this={picker} type="file" accept="image/*,video/*" hidden onchange={upload} />
</div>
<p role="status" class={{ problem }}>
  {problem || progress || 'On the phone, right-click any photo or video in Files and choose Set as wallpaper.'}
</p>

<style>
  .pictures { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .picture { padding: 0; border: 0; aspect-ratio: 16 / 10; overflow: hidden; }
  img { width: 100%; height: 100%; object-fit: cover; display: block; }
  [aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 2px; }
  .colors { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin: 14px 0; }
  .color { width: 26px; height: 26px; padding: 0; border-radius: 50%; border-color: rgb(0 0 0 / 0.2); }
  label { display: flex; align-items: center; gap: 7px; margin-left: 4px; }
  label.chosen { font-weight: 600; }
  input[type='color'] { width: 30px; height: 26px; padding: 0; border: 0; background: none; }
  .own { display: flex; flex-wrap: wrap; gap: 8px; }
  p { margin: 8px 0 0; color: var(--muted); }
  .problem { color: var(--danger); }
</style>
