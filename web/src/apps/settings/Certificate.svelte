<script lang="ts">
  import { Check, Copy } from '@lucide/svelte'

  type System = 'windows' | 'mac' | 'firefox'

  const COMMAND = 'certutil -user -addstore Root "%USERPROFILE%\\Downloads\\moop-ca.crt"'
  const systems: [System, string][] = [['windows', 'Windows'], ['mac', 'Mac'], ['firefox', 'Firefox']]
  const guess = (): System => {
    if (navigator.userAgent.includes('Firefox')) return 'firefox'
    return navigator.userAgent.includes('Mac') ? 'mac' : 'windows'
  }
  let system = $state(guess())
  let copied = $state(false)

  async function copy() {
    await navigator.clipboard.writeText(COMMAND)
    copied = true
    setTimeout(() => (copied = false), 2000)
  }
</script>

<p>
  Your connection is already encrypted. Installing this phone's certificate removes the browser's warning and lets
  VS Code show previews. It is only valid for private network addresses, not for public websites.
</p>
<a class="button" href="/ca.crt" download="moop-ca.crt">Download certificate</a>

<div class="systems" role="group" aria-label="Instructions for">
  {#each systems as [id, name] (id)}<button aria-pressed={system === id} onclick={() => (system = id)}>{name}</button>{/each}
</div>

{#if system === 'windows'}
  <ol>
    <li>Open the downloaded file and choose <b>Install Certificate</b>, then <b>Current User</b>.</li>
    <li>
      Select <b>Place all certificates in the following store</b>. The other choice puts it where browsers don't look,
      and still says the import was successful.
    </li>
    <li>Choose <b>Browse</b>, then <b>Trusted Root Certification Authorities</b>.</li>
    <li>Finish, and answer <b>Yes</b> to the security warning.</li>
    <li>Close every browser window and open Moop again.</li>
  </ol>
  <h3>Or use a command</h3>
  <p>Open Command Prompt, paste this, and answer Yes. It expects the file in your Downloads folder.</p>
  <div class="command">
    <code>{COMMAND}</code>
    <button class="bare" aria-label="Copy command" title="Copy" onclick={copy}>{#if copied}<Check size={15} />{:else}<Copy size={15} />{/if}</button>
  </div>
{:else if system === 'mac'}
  <ol>
    <li>Open the downloaded file. Keychain Access adds it to your login keychain.</li>
    <li>Double-click <b>Moop (this phone)</b> in the list and open <b>Trust</b>.</li>
    <li>Set <b>When using this certificate</b> to <b>Always Trust</b>, and close the window.</li>
    <li>Quit the browser and open Moop again.</li>
  </ol>
{:else}
  <ol>
    <li>In Firefox, open Settings, then Privacy &amp; Security, then <b>View Certificates</b>.</li>
    <li>Under <b>Authorities</b>, choose <b>Import</b> and pick the downloaded file.</li>
    <li>Tick <b>Trust this CA to identify websites</b>.</li>
    <li>Restart Firefox.</li>
  </ol>
{/if}

<style>
  p { margin: 0 0 12px; }
  .button { display: inline-block; padding: 5px 12px; border-radius: var(--radius); background: var(--accent); color: var(--on-accent); text-decoration: none; }
  .button:hover { filter: brightness(1.08); }
  .systems { display: flex; width: fit-content; margin: 20px 0 10px; padding: 2px; border-radius: 8px; background: var(--hover); }
  .systems button { border-color: transparent; background: none; padding: 3px 14px; }
  .systems [aria-pressed='true'] { background: var(--surface); box-shadow: 0 1px 3px rgb(0 0 0 / 0.2); }
  ol { margin: 0; padding-left: 20px; display: grid; gap: 6px; }
  b { font-weight: 600; }
  h3 { margin: 18px 0 4px; font-size: inherit; font-weight: 600; }
  .command { display: flex; align-items: center; gap: 8px; padding: 8px 8px 8px 12px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface-2); }
  code { flex: 1; font: 12.5px/1.5 'Cascadia Mono', Consolas, ui-monospace, monospace; overflow-wrap: anywhere; user-select: all; }
  .command button { width: 28px; height: 28px; flex: none; }
</style>
