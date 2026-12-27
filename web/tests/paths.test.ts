import { expect, it } from 'vitest'
import type { Entry } from '../src/api/files.ts'
import { breadcrumbs, formatSize, freeName, isGallery, previewKind, quote, runCommand, sortEntries } from '../src/apps/files/paths.ts'

const file = (name: string, size = 1): Entry => ({ name, kind: 'file', size, modified: 0 })

it('quotes names so a shell cannot misread them', () => {
  expect(quote("it's; rm")).toBe(`'it'\\''s; rm'`)
  expect(runCommand('my app.py')).toBe("python 'my app.py'\n")
  expect(runCommand('-c.py')).toBe("python './-c.py'\n")
})

it('only runs programs, and never names that would act as key presses', () => {
  expect(runCommand('notes.txt')).toBeNull()
  expect(runCommand('a\x03b.py')).toBeNull()
  expect(runCommand('a\nb.py')).toBeNull()
})

it('builds breadcrumbs from the place down', () => {
  const home = { name: 'Home', path: '/data/home' }
  expect(breadcrumbs(home, '/data/home').map((c) => c.name)).toEqual(['Home'])
  expect(breadcrumbs(home, '/data/home/a/b').at(-1)).toEqual({ name: 'b', path: '/data/home/a/b' })
})

it('sorts naturally with folders first in both directions', () => {
  const entries = [file('b10'), file('b2'), { ...file('z'), kind: 'folder' as const }]
  expect(sortEntries(entries, 'name', false).map((e) => e.name)).toEqual(['z', 'b2', 'b10'])
  expect(sortEntries(entries, 'name', true).map((e) => e.name)).toEqual(['z', 'b10', 'b2'])
})

it('formats sizes', () => {
  expect([999, 1000, 9_960, 999_600, 35_000_000].map(formatSize)).toEqual(['999 B', '1.0 kB', '10 kB', '1.0 MB', '35 MB'])
})

it('previews media and reasonable text only', () => {
  expect(previewKind(file('a.PNG'))).toBe('image')
  expect(previewKind(file('Makefile'))).toBe('text')
  expect(previewKind(file('big.log', 5e6))).toBeNull()
  expect(previewKind(file('clip.MP4', 5e9))).toBe('video')
  expect(previewKind(file('IMG.heic'))).toBe('phone-image')
  expect(previewKind(file('app.apk'))).toBeNull()
  expect(previewKind(file('Menu (1).PDF', 9e6))).toBe('pdf')
})

it('finds a free name without touching the extension', () => {
  const taken = new Set(['a.txt', 'a (2).txt', 'docs', '.env'])
  expect(freeName('b.txt', taken)).toBe('b.txt')
  expect(freeName('a.txt', taken)).toBe('a (3).txt')
  expect(freeName('docs', taken)).toBe('docs (2)')
  expect(freeName('.env', taken)).toBe('.env (2)')
})

it('shows a folder as pictures when most files are', () => {
  expect(isGallery([file('a.jpg'), file('b.mp4'), file('notes.txt')])).toBe(true)
  expect(isGallery([file('a.jpg'), file('notes.txt')])).toBe(false)
  expect(isGallery([])).toBe(false)
})
