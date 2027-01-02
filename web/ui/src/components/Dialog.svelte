<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, onclose, children }: { title: string; onclose?: () => void; children: Snippet } = $props();

  let dialog: HTMLDialogElement;
  const id = $props.id();

  export function open() {
    if (!dialog.open) dialog.showModal();
  }

  export function close() {
    dialog.close();
  }
</script>

<!-- A click on the dialog itself, not its contents, is one on the backdrop. -->
<dialog
  bind:this={dialog}
  aria-labelledby={id}
  onclose={() => {
    // The browser says so a little later, and by then it may be open again.
    if (!dialog.open) onclose?.();
  }}
  onclick={(event) => {
    if (event.target === dialog) dialog.close();
  }}
>
  <div class="contents">
    <div class="top">
      <h2 {id}>{title}</h2>
      <button onclick={() => dialog.close()}>Close</button>
    </div>
    {@render children()}
  </div>
</dialog>

<style>
  dialog {
    width: min(36rem, 100vw - 2rem);
    max-height: calc(100dvh - 2rem);
    padding: 0;
    border: 1px solid var(--line);
    border-radius: var(--panel-radius);
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow);
  }

  dialog::backdrop {
    background: rgb(10 12 16 / 0.55);
  }

  .contents {
    display: grid;
    gap: 1rem;
    padding: 1.25rem;
  }

  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
</style>
