// Runs before the first paint so the page never flashes the wrong theme.
try {
  const choice = localStorage.getItem('moop.theme')
  if (choice === 'light' || choice === 'dark') document.documentElement.dataset.theme = choice
  const clear = localStorage.getItem('moop.glass')
  if (clear !== null) document.documentElement.style.setProperty('--clear', String(clear / 100))
} catch {}
