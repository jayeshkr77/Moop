<script lang="ts">
  import { onDestroy } from 'svelte'
  import { ApiError } from '../api/http.ts'
  import { pairingStatus, requestPairing } from '../api/session.ts'
  import Wallpaper from './Wallpaper.svelte'
  import Wordmark from '../ui/Wordmark.svelte'

  let { onapproved }: { onapproved: () => void } = $props()

  const POLL_MS = 1000
  let code = $state('')
  let problem = $state('')
  let timer: ReturnType<typeof setTimeout>
  let stopped = false

  async function start() {
    code = ''
    problem = ''
    try {
      const ticket = await requestPairing()
      code = ticket.code
      poll(ticket.ticket)
    } catch (e) {
      problem = e instanceof ApiError && e.status === 429
        ? 'Too many browsers are waiting. Approve or deny them on the phone, then try again.'
        : "Couldn't reach the phone. Check that Moop is still on."
    }
  }

  async function poll(ticket: string) {
    // A dropped request is not a decision, so keep asking.
    const status = await pairingStatus(ticket).catch(() => 'pending' as const)
    if (stopped) return
    if (status === 'approved') onapproved()
    else if (status === 'closed') problem = 'The request was denied or timed out.'
    else timer = setTimeout(() => poll(ticket), POLL_MS)
  }

  onDestroy(() => {
    stopped = true
    clearTimeout(timer)
  })
  start()
</script>

<Wallpaper />
<main>
  <h1><Wordmark /></h1>
  {#if problem}
    <p role="alert">{problem}</p>
    <button class="primary" onclick={start}>Ask again</button>
  {:else}
    <p>Open Moop on your phone and approve this browser if it shows the same code.</p>
    <output aria-label="Pairing code">{code ? `${code.slice(0, 3)} ${code.slice(3)}` : ' '}</output>
    <p class="muted">Waiting for approval</p>
  {/if}
</main>

<style>
  main { position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); display: grid; justify-items: start; gap: 14px; width: 390px; max-width: calc(100% - 24px); padding: 26px 30px 28px; background: var(--surface); border: 1px solid var(--line); border-radius: 14px; box-shadow: 0 12px 40px rgb(0 0 0 / 0.25); }
  h1 { font-size: 26px; margin: 0; }
  p { margin: 0; font-size: 14px; }
  .muted { color: var(--muted); }
  output { font-size: 46px; font-weight: 600; font-variant-numeric: tabular-nums; line-height: 1.2; user-select: all; }
</style>
