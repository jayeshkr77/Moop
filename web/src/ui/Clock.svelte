<script lang="ts">
  const format = new Intl.DateTimeFormat(undefined, {
    weekday: 'short', day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit',
  })
  let now = $state(new Date())

  $effect(() => {
    // Wakes only when the minute changes.
    const timer = setTimeout(() => (now = new Date()), 60_000 - (now.getTime() % 60_000) + 50)
    return () => clearTimeout(timer)
  })
</script>

<time datetime={now.toISOString()}>{format.format(now)}</time>

<style>
  time { font-variant-numeric: tabular-nums; }
</style>
