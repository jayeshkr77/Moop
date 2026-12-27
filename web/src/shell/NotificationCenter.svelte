<script lang="ts">
  import { X } from '@lucide/svelte'
  import Installer from './Installer.svelte'
  import { notifications } from './notifications.svelte.ts'

  let { showTools, storageLocked, ontoolslater, onclose }: {
    showTools: boolean
    storageLocked: boolean
    ontoolslater: () => void
    onclose: () => void
  } = $props()

  const time = new Intl.DateTimeFormat(undefined, { timeStyle: 'short' })
  const empty = $derived(!showTools && !storageLocked && notifications.items.length === 0)

  $effect(() => {
    // Anything arriving while this is open has been seen.
    void notifications.items
    notifications.markSeen()
  })
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') onclose() }} />

<aside aria-label="Notifications">
  {#if storageLocked}
    <article>
      <h2>Your phone's files are locked</h2>
      <p>To see photos, videos and downloads here, open Moop on the phone and tap Allow access.</p>
    </article>
  {/if}
  {#if showTools}
    <article>
      <h2>Developer tools</h2>
      <button class="bare close" aria-label="Hide developer tools" title="Hide. You can find this in Settings later." onclick={ontoolslater}><X size={14} /></button>
      <Installer part="tools" />
    </article>
  {/if}
  {#each notifications.items as item (item.id)}
    <article>
      <h2>{item.title}</h2>
      <button class="bare close" aria-label="Dismiss" onclick={() => notifications.dismiss(item.id)}><X size={14} /></button>
      {#if item.body}<p>{item.body}</p>{/if}
      <time>{time.format(item.at)}</time>
    </article>
  {/each}
  {#if empty}<article class="empty">No notifications</article>{/if}
  {#if notifications.items.length > 1}<button class="clear" onclick={() => notifications.clear()}>Clear all</button>{/if}
</aside>

<style>
  aside { position: absolute; z-index: 3; top: calc(var(--menubar) + 8px); right: 8px; width: 330px; max-height: calc(100% - var(--menubar) - 16px); overflow: auto; display: grid; gap: 8px; animation: arrive 140ms ease-out; }
  @keyframes arrive { from { transform: translateX(24px); opacity: 0; } }
  .clear { justify-self: end; }
</style>
