<script lang="ts">
  import { setup } from '../../api/setup.svelte.ts'
  import { CLOSED, REPLACED, REVOKED, startBrowser } from '../../api/web.ts'
  import Installer from '../../shell/Installer.svelte'
  import type { AppProps } from '../../shell/registry.ts'
  import { Screen } from './screen.ts'
  import { Sound } from './sound.ts'

  let { active, close }: AppProps = $props()

  const RETRY_MS = 1000

  type Stage = 'opening' | 'open' | 'replaced' | 'failed'
  let stage = $state<Stage>('opening')
  let problem = $state('')
  /** Changing it connects again. */
  let attempt = $state(0)
  let view = $state<HTMLElement>()
  let screen = $state.raw<Screen>()
  let sound: Sound | undefined

  const installed = $derived(setup.parts.browser?.state === 'ready')

  $effect(() => {
    void attempt
    if (installed && view) return connect(view)
  })

  function connect(target: HTMLElement) {
    let left = false
    let retry: ReturnType<typeof setTimeout>
    stage = 'opening'
    startBrowser(devicePixelRatio).then(
      () => {
        if (left) return
        sound = new Sound()
        screen = new Screen(target, {
          onready: () => (stage = 'open'),
          oncopy: (text) => navigator.clipboard.writeText(text).catch(() => {}),
          onclose: (code) => {
            sound?.close()
            if (code === CLOSED) close()
            else if (code === REPLACED) stage = 'replaced'
            else if (code !== REVOKED) retry = setTimeout(() => attempt++, RETRY_MS)
          },
        })
      },
      (e: Error) => {
        if (left) return
        problem = e.message
        stage = 'failed'
      },
    )
    return () => {
      left = true
      clearTimeout(retry)
      screen?.close()
      sound?.close()
      screen = sound = undefined
    }
  }

  $effect(() => {
    if (active && stage === 'open') screen?.focus()
  })
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="browser" onpointerdowncapture={() => sound?.allow()} onkeydowncapture={() => sound?.allow()}>
  {#key attempt}<div class="view" bind:this={view}></div>{/key}
  {#if setup.parts.browser && !installed}
    <div class="cover"><h2>Install Chromium to browse the web</h2><div class="installer"><Installer part="browser" /></div></div>
  {:else if stage === 'failed'}
    <div class="cover" role="alert"><p>{problem}</p><button onclick={() => attempt++}>Try again</button></div>
  {:else if stage === 'replaced'}
    <div class="cover"><p>The browser is open in another window.</p><button onclick={() => attempt++}>Use it here</button></div>
  {:else if stage === 'opening'}
    <div class="cover" role="status"><p>Opening Chromium</p></div>
  {/if}
</div>

<style>
  .browser { position: relative; height: 100%; background: var(--surface); }
  .view { height: 100%; }
  .cover { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 12px; padding: 24px; background: var(--surface); color: var(--muted); text-align: center; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; color: var(--text); }
  p { margin: 0; }
  .installer { width: min(340px, 100%); }
</style>
