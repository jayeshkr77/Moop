<script lang="ts">
  let { message, action, onconfirm, onclose }: { message: string; action: string; onconfirm: () => void; onclose: () => void } = $props()
</script>

<dialog {@attach (d) => d.showModal()} {onclose}>
  <p>{message}</p>
  <form method="dialog">
    <button>Cancel</button>
    <button class="danger" onclick={onconfirm}>{action}</button>
  </form>
</dialog>

<style>
  dialog { background: var(--surface); color: var(--text); border: 1px solid var(--line); border-radius: var(--radius-window); padding: 18px 20px; max-width: 400px; }
  dialog::backdrop { background: rgb(0 0 0 / 0.35); }
  p { margin: 0 0 16px; overflow-wrap: anywhere; }
  form { display: flex; justify-content: flex-end; gap: 8px; }
  .danger { background: var(--danger); border-color: var(--danger); color: var(--surface); }
</style>
