<script lang="ts">
  let { share, label }: { share: number; label: string } = $props()
</script>

<div role="meter" aria-label={label} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(share * 100)}>
  <span style="width:{Math.min(1, share) * 100}%"></span>
</div>

<style>
  div { height: 6px; border-radius: 3px; background: light-dark(rgb(0 0 0 / 0.09), rgb(255 255 255 / 0.12)); overflow: hidden; }
  span { display: block; height: 100%; border-radius: 0 3px 3px 0; background: light-dark(#257de0, #338ced); transition: width 300ms ease-out; }
</style>
