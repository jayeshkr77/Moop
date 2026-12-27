<script lang="ts">
  import { Globe, Info, Palette, ShieldCheck, Wrench } from '@lucide/svelte'
  import Installer from '../../shell/Installer.svelte'
  import type { AppProps } from '../../shell/registry.ts'
  import { glass } from '../../shell/glass.svelte.ts'
  import { theme, type ThemeChoice } from '../../shell/theme.svelte.ts'
  import Certificate from './Certificate.svelte'
  import WallpaperPicker from './WallpaperPicker.svelte'

  let { session, launch }: AppProps = $props()

  const themes: [ThemeChoice, string][] = [['light', 'Light'], ['dark', 'Dark'], ['system', 'Auto']]
  const pages = [
    { id: 'appearance', name: 'Appearance', Icon: Palette },
    { id: 'tools', name: 'Developer tools', Icon: Wrench },
    { id: 'browser', name: 'Browser', Icon: Globe },
    { id: 'certificate', name: 'Certificate', Icon: ShieldCheck },
    { id: 'about', name: 'About', Icon: Info },
  ] as const
  let current = $state<(typeof pages)[number]['id']>('appearance')
</script>

<div class="split">
  <nav class="sidebar" aria-label="Settings">
    {#each pages as { id, name, Icon } (id)}
      <button class={['bare', { here: id === current }]} aria-current={id === current ? 'page' : undefined} onclick={() => (current = id)}>
        <Icon size={17} strokeWidth={1.7} />{name}
      </button>
    {/each}
  </nav>
  <div class="page">
    <h2>{pages.find((p) => p.id === current)!.name}</h2>
    {#if current === 'appearance'}
      <fieldset>
        <legend class="hidden">Light or dark</legend>
        {#each themes as [value, label] (value)}
          <label>
            <input type="radio" name="theme" {value} checked={theme.choice === value} onchange={() => theme.set(value)} />
            <span class="sample {value}" aria-hidden="true"><i></i></span>{label}
          </label>
        {/each}
      </fieldset>
      <h3 id="glass">Glass</h3>
      <div class="glass">
        <span>Solid</span>
        <input type="range" min="0" max="100" step="5" aria-labelledby="glass" value={glass.percent} oninput={(e) => glass.set(e.currentTarget.valueAsNumber)} />
        <span>Clear</span>
      </div>
      {#if glass.turnedOff}<p class="note">This computer is set to reduce transparency, so glass stays solid. In Windows, turn on Transparency effects in Settings, Accessibility, Visual effects.</p>{/if}
      <h3>Wallpaper</h3>
      <WallpaperPicker {launch} />
    {:else if current === 'tools'}
      <Installer part="tools" />
    {:else if current === 'browser'}
      <Installer part="browser" />
    {:else if current === 'certificate'}
      <Certificate />
    {:else}
      <p>Moop {session.version}, mobile desktop.</p>
      <p>To disconnect this browser, revoke it in the phone app.</p>
    {/if}
  </div>
</div>

<style>
  h2 { margin: 0 0 16px; font-size: 20px; font-weight: 600; }
  h3 { margin: 24px 0 8px; font-size: inherit; font-weight: 600; }
  p { margin: 0 0 6px; }
  .page { max-width: none; }
  .page > :global(*) { max-width: 66ch; }
  fieldset { display: flex; gap: 18px; border: 0; padding: 0; margin: 0; }
  .hidden { position: absolute; clip-path: inset(50%); }
  label { display: grid; justify-items: center; gap: 6px; }
  label input { position: absolute; opacity: 0; }
  .glass { display: flex; align-items: center; gap: 12px; color: var(--muted); }
  .glass input { width: 240px; accent-color: var(--accent); }
  .note { margin-top: 8px; color: var(--muted); }
  /* A tiny desktop with one window, in the colours the choice gives. */
  .sample { display: block; width: 88px; height: 56px; padding: 14px 0 0 18px; border-radius: 8px; overflow: hidden; box-shadow: 0 0 0 1px var(--line); }
  .sample i { display: block; height: 100%; border-radius: 5px 0 0; background: linear-gradient(var(--bar) 9px, var(--body) 9px); box-shadow: 0 2px 8px rgb(0 0 0 / 0.3); }
  .light { background: #b9d0d6; --bar: #e8ebec; --body: #fff; }
  .dark { background: #24353b; --bar: #3a4144; --body: #1b1e1f; }
  .system { background: linear-gradient(100deg, #b9d0d6 50%, #24353b 50%); --bar: #8f9799; --body: #d5d9da; }
  .system i { background: linear-gradient(100deg, #fff 36%, #1b1e1f 36%); }
  input:checked + .sample { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4.500px var(--accent); }
  input:focus-visible + .sample { outline: 2px solid var(--accent); outline-offset: 6px; }
</style>
