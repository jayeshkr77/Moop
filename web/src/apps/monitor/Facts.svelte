<script lang="ts">
  /** Pairs of name and value. Those without a value are left out. */
  let { facts }: { facts: [string, string | number | null | undefined][] } = $props()
</script>

<dl>
  {#each facts.filter(([, value]) => value) as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}
</dl>

<style>
  dl { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 0 32px; margin: 0; }
  div { display: flex; justify-content: space-between; gap: 16px; padding: 7px 0; border-bottom: 1px solid color-mix(in srgb, var(--line) 55%, transparent); }
  dt { color: var(--muted); white-space: nowrap; }
  dd { margin: 0; text-align: right; font-variant-numeric: tabular-nums; }
</style>
