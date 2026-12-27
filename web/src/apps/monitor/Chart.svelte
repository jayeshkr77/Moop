<script lang="ts">
  import { KEPT, type Reading } from './history.svelte.ts'

  interface Series {
    name: string
    value: (reading: Reading) => number
  }

  let { label, readings, series, max, format }: {
    label: string
    readings: Reading[]
    /** At most two. They share one scale. */
    series: Series[]
    max: number
    format: (value: number) => string
  } = $props()

  const HEIGHT = 140
  const TOP = 8
  const SCALE = 66
  let width = $state(400)
  let hovered = $state<number | null>(null)

  const plot = $derived(Math.max(1, width - SCALE))
  // The newest reading is always at the right edge.
  const x = (index: number) => plot - ((readings.length - 1 - index) / (KEPT - 1)) * plot
  const y = (value: number) => TOP + (1 - Math.min(1, Math.max(0, value / max))) * (HEIGHT - TOP)
  const line = (s: Series) => readings.map((r, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(s.value(r)).toFixed(1)}`).join('')
  const area = (s: Series) => `${line(s)}L${plot} ${HEIGHT}L${x(0).toFixed(1)} ${HEIGHT}Z`

  // Follows the pointer's place, not the reading, as readings move left every second.
  const index = $derived.by(() => {
    if (hovered === null || !readings.length) return null
    const fromEnd = Math.round(((plot - hovered) / plot) * (KEPT - 1))
    return Math.min(readings.length - 1, Math.max(0, readings.length - 1 - fromEnd))
  })

  function when(i: number) {
    const ago = Math.round((readings.at(-1)!.at - readings[i]!.at) / 1000)
    return ago ? `${ago} s ago` : 'Now'
  }
</script>

<figure>
  {#if series.length > 1}
    <figcaption>
      {#each series as s, i (s.name)}<span><i class="s{i}"></i>{s.name}</span>{/each}
    </figcaption>
  {/if}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="plot"
    bind:clientWidth={width}
    onpointermove={(e) => (hovered = e.clientX - e.currentTarget.getBoundingClientRect().x)}
    onpointerleave={() => (hovered = null)}
  >
    <svg {width} height={HEIGHT + 20} role="img" aria-label="{label}, last two minutes">
      {#each [1, 0.5, 0] as share (share)}
        <line class="grid" x1="0" x2={plot} y1={y(max * share)} y2={y(max * share)} />
        <text x={plot + 7} y={y(max * share) + 4}>{format(max * share)}</text>
      {/each}
      <text x="0" y={HEIGHT + 16}>2 min ago</text>
      <text x={plot} y={HEIGHT + 16} text-anchor="end">Now</text>
      {#if readings.length > 1}
        {#each series as s, i (s.name)}
          {#if series.length === 1}<path class="area s{i}" d={area(s)} />{/if}
          <path class="line s{i}" d={line(s)} />
        {/each}
      {/if}
      {#if index !== null}
        <line class="cross" x1={x(index)} x2={x(index)} y1={TOP} y2={HEIGHT} />
        {#each series as s, i (s.name)}<circle class="s{i}" cx={x(index)} cy={y(s.value(readings[index]!))} r="4" />{/each}
      {/if}
    </svg>
    {#if index !== null}
      <div class={['tip', { before: x(index) > plot / 2 }]} style="left:{x(index)}px">
        {#each series as s, i (s.name)}
          <div>{#if series.length > 1}<i class="s{i}"></i>{/if}<b>{format(s.value(readings[index]!))}</b> {series.length > 1 ? s.name : ''}</div>
        {/each}
        <small>{when(index)}</small>
      </div>
    {/if}
  </div>
</figure>

<style>
  figure { margin: 0; min-width: 0; }
  figcaption { display: flex; gap: 16px; margin-bottom: 4px; }
  i { display: inline-block; width: 12px; height: 2px; border-radius: 1px; background: var(--color); vertical-align: middle; margin-right: 6px; }
  .s0 { --color: light-dark(#257de0, #338ced); }
  .s1 { --color: light-dark(#f47230, #e76624); }
  .plot { position: relative; }
  svg { display: block; position: absolute; }
  .plot { height: 160px; }
  .grid { stroke: var(--line); opacity: 0.6; }
  text { fill: var(--muted); font-size: 11.5px; font-variant-numeric: tabular-nums; }
  .line { fill: none; stroke: var(--color); stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  .area { fill: var(--color); opacity: 0.12; }
  .cross { stroke: var(--muted); }
  circle { fill: var(--color); stroke: var(--surface); stroke-width: 2; }
  .tip { position: absolute; top: 6px; margin-left: 10px; padding: 5px 10px; background: var(--surface); border: 1px solid var(--line); border-radius: 7px; box-shadow: 0 3px 12px rgb(0 0 0 / 0.16); pointer-events: none; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .tip.before { transform: translateX(calc(-100% - 20px)); }
  small { color: var(--muted); font-size: 12px; }
</style>
