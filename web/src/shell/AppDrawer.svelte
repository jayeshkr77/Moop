<script lang="ts">
  import { Search } from '@lucide/svelte'
  import { placeList } from '../api/places.svelte.ts'
  import AppIcon from '../ui/AppIcon.svelte'
  import FolderIcon from '../ui/icons/FolderIcon.svelte'
  import { apps } from './registry.ts'

  let { launch, onclose }: { launch: (app: string, request?: unknown) => void; onclose: () => void } = $props()

  let query = $state('')
  const matches = (name: string) => name.toLowerCase().includes(query.trim().toLowerCase())
  const foundApps = $derived(apps.filter((app) => matches(app.name)))
  const foundFolders = $derived(placeList.all.filter((place) => place.readable && matches(place.name)))

  function open(app: string, request?: unknown) {
    onclose()
    launch(app, request)
  }

  function openFirst(event: SubmitEvent) {
    event.preventDefault()
    if (foundApps[0]) open(foundApps[0].id)
    else if (foundFolders[0]) open('files', { folder: foundFolders[0].path })
  }

  /** Arrow keys move between the items as they are laid out on screen. */
  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') return onclose()
    if (!event.key.startsWith('Arrow')) return
    const drawer = event.currentTarget as HTMLElement
    const items = [...drawer.querySelectorAll<HTMLElement>('ul button')]
    const from = items.indexOf(document.activeElement as HTMLElement)
    if (from < 0 && event.key !== 'ArrowDown') return
    event.preventDefault()
    if (from < 0) return items[0]?.focus()
    if (event.key === 'ArrowLeft') return items[from - 1]?.focus()
    if (event.key === 'ArrowRight') return items[from + 1]?.focus()
    const here = items[from]!.getBoundingClientRect()
    const down = event.key === 'ArrowDown'
    const distance = (item: HTMLElement) => {
      const { x, y } = item.getBoundingClientRect()
      const rows = down ? y - here.y : here.y - y
      return rows > 10 ? rows * 10 + Math.abs(x - here.x) : Infinity
    }
    const next = items.toSorted((a, b) => distance(a) - distance(b))[0]!
    if (distance(next) < Infinity) next.focus()
    else if (!down) drawer.querySelector('input')?.focus()
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="drawer"
  role="dialog"
  aria-label="Apps"
  tabindex="-1"
  {onkeydown}
  onclick={(e) => { if (!(e.target as HTMLElement).closest('button, form')) onclose() }}
>
  <form onsubmit={openFirst}>
    <Search size={16} />
    <input aria-label="Search apps and folders" placeholder="Search" bind:value={query} spellcheck="false" autocomplete="off" {@attach (input) => input.focus()} />
  </form>
  {#if foundApps.length}
    <ul class="apps" aria-label="Apps">
      {#each foundApps as app (app.id)}
        <li><button onclick={() => open(app.id)}><AppIcon icon={app.icon} size={76} /><span>{app.name}</span></button></li>
      {/each}
    </ul>
  {/if}
  {#if foundFolders.length}
    <h2>Phone folders</h2>
    <ul class="folders" aria-label="Phone folders">
      {#each foundFolders as place (place.path)}
        <li><button onclick={() => open('files', { folder: place.path })}><FolderIcon size={46} /><span>{place.name}</span></button></li>
      {/each}
    </ul>
  {/if}
  {#if !foundApps.length && !foundFolders.length}<p>Nothing called "{query}"</p>{/if}
</div>

<style>
  .drawer { position: absolute; inset: 0; z-index: 1; padding: calc(var(--menubar) + 5vh) 24px 110px; overflow: auto; display: flex; flex-direction: column; align-items: center; color: #fff; background: rgb(20 24 26 / 0.42); backdrop-filter: blur(36px) saturate(1.5); outline: none; animation: open 170ms ease-out; }
  @keyframes open { from { opacity: 0; } }
  form { display: flex; align-items: center; gap: 8px; width: min(280px, 100%); padding: 0 11px; margin-bottom: 5vh; border: 1px solid rgb(255 255 255 / 0.22); border-radius: 9px; background: rgb(255 255 255 / 0.14); flex: none; }
  form:focus-within { border-color: rgb(255 255 255 / 0.55); }
  input { flex: 1; min-width: 0; height: 32px; padding: 0; font: inherit; color: inherit; background: none; border: 0; outline: none; }
  input::placeholder { color: rgb(255 255 255 / 0.7); }
  ul { display: flex; flex-wrap: wrap; justify-content: center; margin: 0; padding: 0; list-style: none; max-width: 980px; animation: rise 200ms cubic-bezier(0.2, 0.8, 0.3, 1); }
  @keyframes rise { from { transform: scale(1.06); } }
  h2 { margin: 5vh 0 10px; font-size: 13px; font-weight: 600; opacity: 0.8; }
  button { display: grid; justify-items: center; align-content: start; gap: 8px; background: none; border: 0; border-radius: 14px; color: inherit; }
  .apps button { width: 140px; padding: 14px 6px; }
  .folders button { width: 104px; padding: 10px 6px; gap: 4px; font-size: 13px; }
  button:hover { background: rgb(255 255 255 / 0.1); }
  button:active { filter: brightness(0.8); }
  button:focus-visible { outline-color: #fff; outline-offset: -2px; }
  span { text-shadow: 0 1px 3px rgb(0 0 0 / 0.5); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  p { margin: 0; }
</style>
