<script lang="ts">
  import { getSession, type Session } from './api/session.ts'
  import Desktop from './shell/Desktop.svelte'
  import Opening from './shell/Opening.svelte'
  import Pairing from './shell/Pairing.svelte'

  type View = { name: 'loading' } | { name: 'pairing' } | { name: 'unreachable' } | { name: 'desktop'; session: Session }

  let view = $state<View>({ name: 'loading' })

  async function load() {
    try {
      const session = await getSession()
      view = session ? { name: 'desktop', session } : { name: 'pairing' }
    } catch {
      view = { name: 'unreachable' }
    }
  }

  load()
</script>

{#if view.name === 'desktop'}
  <Desktop session={view.session} onrevoked={() => (view = { name: 'pairing' })} />
{:else if view.name === 'pairing'}
  <Pairing onapproved={load} />
{:else if view.name === 'unreachable'}
  <main class="message">
    <p>The phone isn't answering. Check that Moop is on and both devices share a network.</p>
    <button class="primary" onclick={load}>Try again</button>
  </main>
{/if}

<!-- Drawn over the page while it loads underneath, so it never adds waiting time. -->
<Opening />

<style>
  .message { height: 100%; display: grid; place-content: center; justify-items: center; gap: 12px; padding: 24px; text-align: center; }
  p { max-width: 36ch; margin: 0; }
</style>
