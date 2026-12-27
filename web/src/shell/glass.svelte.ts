const KEY = 'moop.glass'
/** Matches --clear in base.css. */
const DEFAULT = 60

function load(): number {
  const saved = localStorage.getItem(KEY)
  const percent = Number(saved)
  return saved !== null && percent >= 0 && percent <= 100 ? percent : DEFAULT
}

/** How see-through windows, menus and bars are. theme.js applies the saved choice before the first paint. */
class Glass {
  percent = $state(load())
  /** The computer asks for less transparency, which wins over the choice made here. */
  readonly turnedOff = matchMedia('(prefers-reduced-transparency: reduce)').matches

  set(percent: number) {
    this.percent = percent
    document.documentElement.style.setProperty('--clear', String(percent / 100))
    try {
      localStorage.setItem(KEY, String(percent))
    } catch {
      // The choice lasts until the page closes.
    }
  }
}

export const glass = new Glass()
