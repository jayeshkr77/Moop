<script lang="ts">
  import { notifications } from './notifications.svelte.ts'
</script>

<div role="status">
  {#if notifications.banner}
    {#key notifications.banner.id}
      <article>
        <h2>{notifications.banner.title}</h2>
        {#if notifications.banner.body}<p>{notifications.banner.body}</p>{/if}
      </article>
    {/key}
  {/if}
</div>

<style>
  div { position: absolute; z-index: 3; top: calc(var(--menubar) + 8px); right: 8px; width: 330px; pointer-events: none; }
  article { animation: arrive 140ms ease-out; }
  @keyframes arrive { from { transform: translateX(24px); opacity: 0; } }
</style>
