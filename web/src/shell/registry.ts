import type { Component } from 'svelte'
import type { Session } from '../api/session.ts'
import BrowserIcon from '../ui/icons/BrowserIcon.svelte'
import CodeIcon from '../ui/icons/CodeIcon.svelte'
import FilesIcon from '../ui/icons/FilesIcon.svelte'
import MonitorIcon from '../ui/icons/MonitorIcon.svelte'
import SettingsIcon from '../ui/icons/SettingsIcon.svelte'
import TerminalIcon from '../ui/icons/TerminalIcon.svelte'
import type { Size } from './geometry.ts'

export interface AppProps {
  session: Session
  /** Whether this app's window is in front, and so should have the keyboard. */
  active: boolean
  /** Opens another app, optionally asking it to do something. */
  launch: (app: string, request?: unknown) => void
  /** Closes this app's window. */
  close: () => void
  /** The latest request from another app. A new object each time, even if equal. */
  request: unknown
}

export interface AppDefinition {
  id: string
  name: string
  /** SVG shapes that fill a 64 by 64 tile. */
  icon: Component
  size: Size
  /** Loaded on first open, so apps you don't use cost nothing. */
  load: () => Promise<{ default: Component<AppProps> }>
}

/** To add an app to the desktop, add a folder under apps/ and one entry here. */
export const apps: AppDefinition[] = [
  {
    id: 'files',
    name: 'Files',
    icon: FilesIcon,
    size: { w: 960, h: 580 },
    load: () => import('../apps/files/Files.svelte'),
  },
  {
    id: 'browser',
    name: 'Browser',
    icon: BrowserIcon,
    size: { w: 1080, h: 680 },
    load: () => import('../apps/browser/Browser.svelte'),
  },
  {
    id: 'code',
    name: 'VS Code',
    icon: CodeIcon,
    size: { w: 1180, h: 740 },
    load: () => import('../apps/code/Code.svelte'),
  },
  {
    id: 'terminal',
    name: 'Terminal',
    icon: TerminalIcon,
    size: { w: 820, h: 500 },
    load: () => import('../apps/terminal/Terminal.svelte'),
  },
  {
    id: 'monitor',
    name: 'Monitor',
    icon: MonitorIcon,
    size: { w: 900, h: 660 },
    load: () => import('../apps/monitor/Monitor.svelte'),
  },
  {
    id: 'settings',
    name: 'Settings',
    icon: SettingsIcon,
    size: { w: 800, h: 600 },
    load: () => import('../apps/settings/Settings.svelte'),
  },
]

/** Opened when no windows are restored, so the desktop never starts empty. */
export const FIRST_APP = 'files'

export const findApp = (id: string) => apps.find((app) => app.id === id)
