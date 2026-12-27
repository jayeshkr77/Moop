<script lang="ts">
  import { setup, type Part } from '../api/setup.svelte.ts'

  let { part }: { part: Part } = $props()

  const about = {
    tools: { installed: 'Python, Git and the VS Code server are installed.', offer: 'Python, Git and the VS Code server. Uses about 700 MB on the phone.' },
    browser: { installed: 'Chromium is installed.', offer: 'The browser Google Chrome is built on. Uses about 1.4 GB on the phone.' },
  }
  const status = $derived(setup.parts[part])
</script>

{#if status?.state === 'running'}
  <p>{status.step}</p>
  <progress aria-label={status.step}></progress>
  <p class="detail">{status.detail}</p>
{:else if status?.state === 'ready'}
  <p>{about[part].installed}</p>
{:else if status}
  <p>{status.state === 'failed' ? status.message : about[part].offer}</p>
  <button class="primary" onclick={() => setup.start(part)}>{status.state === 'failed' ? 'Try again' : 'Install'}</button>
{/if}

<style>
  p { margin: 0 0 8px; }
  .detail { color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-height: 1.45em; }
  progress { display: block; width: 100%; height: 4px; margin-bottom: 8px; accent-color: var(--accent); }
</style>
