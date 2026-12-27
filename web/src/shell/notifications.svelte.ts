export interface Notification {
  id: number
  title: string
  body: string
  at: Date
}

const BANNER_MS = 5000
const KEPT = 50

/** Things that happened. Each shows briefly as a banner, then stays in the notification centre. */
class Notifications {
  items = $state.raw<Notification[]>([])
  banner = $state.raw<Notification | null>(null)
  unseen = $state(0)
  #nextId = 1
  #timer: ReturnType<typeof setTimeout> | undefined

  notify(title: string, body = '') {
    const item = { id: this.#nextId++, title, body, at: new Date() }
    this.items = [item, ...this.items].slice(0, KEPT)
    this.unseen++
    this.banner = item
    clearTimeout(this.#timer)
    this.#timer = setTimeout(() => (this.banner = null), BANNER_MS)
  }

  dismiss(id: number) {
    this.items = this.items.filter((item) => item.id !== id)
  }

  clear() {
    this.items = []
  }

  markSeen() {
    this.unseen = 0
    this.banner = null
  }
}

export const notifications = new Notifications()
