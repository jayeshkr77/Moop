export type ThemeChoice = 'system' | 'light' | 'dark'

const KEY = 'moop.theme'

class Theme {
  choice = $state<ThemeChoice>((document.documentElement.dataset.theme as ThemeChoice) ?? 'system')

  isDark() {
    return this.choice === 'dark' || (this.choice === 'system' && matchMedia('(prefers-color-scheme: dark)').matches)
  }

  set(choice: ThemeChoice) {
    this.choice = choice
    if (choice === 'system') delete document.documentElement.dataset.theme
    else document.documentElement.dataset.theme = choice
    try {
      localStorage.setItem(KEY, choice)
    } catch {
      // Storage may be disabled. The choice lasts until the page closes.
    }
  }
}

export const theme = new Theme()
