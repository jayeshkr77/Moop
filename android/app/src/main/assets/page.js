// Added to every page. Android opens <select> lists in a dialog on the phone, where the viewer
// can't see it, so this draws them in the page instead.
(() => {
  if (window.__moop) return
  window.__moop = true
  let list = null
  const close = () => { list?.remove(); list = null }

  const open = (select) => {
    const box = select.getBoundingClientRect()
    list = document.createElement('div')
    const root = list.attachShadow({ mode: 'closed' })
    const menu = document.createElement('div')
    const below = innerHeight - box.bottom
    const up = below < 200 && box.top > below
    menu.style.cssText = `position:fixed;z-index:2147483647;left:${box.left}px;min-width:${box.width}px;`
      + (up ? `bottom:${innerHeight - box.top + 2}px;` : `top:${box.bottom + 2}px;`)
      + `max-height:${Math.min(320, (up ? box.top : below) - 8)}px;overflow:auto;background:#fff;color:#1a1f20;`
      + 'border:1px solid #c3c9ca;border-radius:6px;box-shadow:0 4px 14px #0003;padding:4px;font:14px system-ui'
    for (const option of select.options) {
      if (option.hidden) continue
      const item = document.createElement('div')
      item.textContent = option.label
      item.style.cssText = `padding:4px 10px;border-radius:4px;white-space:nowrap;cursor:default;${option.disabled ? 'opacity:.5;' : ''}`
        + (option.selected ? 'background:#d4e3df;' : '')
      if (!option.disabled) {
        item.onmouseenter = () => (item.style.background = '#e3e7e7')
        item.onmouseleave = () => (item.style.background = option.selected ? '#d4e3df' : '')
        item.onmousedown = (event) => {
          event.preventDefault()
          event.stopPropagation()
          close()
          if (option.selected) return
          option.selected = true
          select.dispatchEvent(new Event('input', { bubbles: true }))
          select.dispatchEvent(new Event('change', { bubbles: true }))
        }
      }
      menu.append(item)
    }
    root.append(menu)
    document.documentElement.append(list)
  }

  addEventListener('mousedown', (event) => {
    if (list && event.composedPath().includes(list)) return
    const wasOpen = list !== null
    close()
    const select = event.composedPath().find((e) => e instanceof HTMLSelectElement)
    if (!select || select.multiple || select.size > 1) return
    event.preventDefault()
    select.focus()
    if (!wasOpen && !select.disabled) open(select)
  }, true)
  addEventListener('keydown', (event) => { if (event.key === 'Escape') close() }, true)
  addEventListener('resize', close)
  addEventListener('scroll', (event) => { if (event.target !== list) close() }, true)
})()
