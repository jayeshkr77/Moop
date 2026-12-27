<script lang="ts">
  import { editorUrl, wakeEditor } from '../../api/editor.ts'
  import { placeList } from '../../api/places.svelte.ts'
  import { setup } from '../../api/setup.svelte.ts'
  import Installer from '../../shell/Installer.svelte'
  import type { AppProps } from '../../shell/registry.ts'
  import { join } from '../files/paths.ts'

  interface CodeRequest {
    folder: string
    file?: string
  }

  let { active, request }: AppProps = $props()

  const LAST_FOLDER = 'moop.code-folder'
  let wanted: CodeRequest
  let url = $state('')
  let loaded = $state(false)
  let problem = $state('')
  let frame = $state<HTMLIFrameElement>()

  const installed = $derived(setup.parts.tools?.state === 'ready')
  const home = $derived(placeList.home?.path)

  $effect(() => {
    if (!installed || !home) return
    wanted = (request as CodeRequest | undefined) ?? { folder: localStorage.getItem(LAST_FOLDER) ?? join(home, 'projects') }
    open()
  })

  $effect(() => {
    if (active && loaded) frame?.focus()
  })

  async function open() {
    problem = ''
    const { folder, file } = wanted
    try {
      await wakeEditor()
      const next = editorUrl(location.host, folder, file)
      if (next !== url) loaded = false
      url = next
      localStorage.setItem(LAST_FOLDER, folder)
    } catch (e) {
      problem = (e as Error).message
    }
  }
</script>

<div class="code">
  {#if url && installed}
    <iframe bind:this={frame} src={url} title="VS Code" allow="clipboard-read; clipboard-write; fullscreen" onload={() => (loaded = true)}></iframe>
  {/if}
  {#if problem}
    <div class="cover" role="alert"><p>{problem}</p><button onclick={open}>Try again</button></div>
  {:else if setup.parts.tools && !installed}
    <div class="cover"><h2>VS Code comes with the developer tools</h2><div class="tools"><Installer part="tools" /></div></div>
  {:else if !loaded}
    <div class="cover" role="status"><p>Starting VS Code</p></div>
  {/if}
</div>

<style>
  .code { position: relative; height: 100%; background: var(--surface); }
  iframe { display: block; width: 100%; height: 100%; border: 0; }
  .cover { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 12px; padding: 24px; background: var(--surface); color: var(--muted); text-align: center; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; color: var(--text); }
  p { margin: 0; }
  .tools { width: min(340px, 100%); }
</style>
