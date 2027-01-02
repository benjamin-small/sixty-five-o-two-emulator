<script lang="ts">
  import { explainOnPointing, setting } from "../lib/explaining.svelte";
  import { SHORTCUTS } from "../lib/shortcuts";
  import Dialog from "./Dialog.svelte";

  /** Whether a PC is on, which lacks what some of them do. */
  let { pc }: { pc: boolean } = $props();

  const shown = $derived(SHORTCUTS.filter(({ notOnPc }) => !pc || !notOnPc));

  let dialog: Dialog;

  export function open() {
    dialog.open();
  }
</script>

{#snippet keys(text: string)}
  {#each text.split("+") as key, index (index)}{#if index > 0}+{/if}<kbd>{key}</kbd>{/each}
{/snippet}

<Dialog bind:this={dialog} title="Debugger keys">
  <p>The ones with Ctrl work anywhere, even in the middle of a game. The others work once you click the code or Tab to it.</p>
  <table>
    <thead>
      <tr><th scope="col">What it does</th><th scope="col">Anywhere</th><th scope="col">In the code</th></tr>
    </thead>
    <tbody>
      {#each shown as { does, anywhere, inCode } (does)}
        <tr>
          <th scope="row">{does}</th>
          <td>{#if anywhere}{@render keys(anywhere)}{/if}</td>
          <td>{#if inCode}{@render keys(inCode)}{/if}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p>
    To change the panes, Tab to the line between two of them and press the arrow keys, or Enter to put it back. The dots
    in a pane's corner fold it, move it, or make it fill the window.
  </p>
  <label>
    <input type="checkbox" checked={setting.onPointing} onchange={(event) => explainOnPointing(event.currentTarget.checked)} />
    Explain what I point at. The ? key works either way.
  </label>
</Dialog>

<style>
  table {
    border-collapse: collapse;
  }

  th,
  td {
    padding: 0.375rem 0.75rem 0.375rem 0;
    border-top: 1px solid var(--line);
    font-weight: inherit;
    text-align: left;
    vertical-align: baseline;
  }

  table + p,
  table ~ label {
    margin-top: 1rem;
  }

  td {
    white-space: nowrap;
  }

  thead th {
    border: 0;
    color: var(--muted);
    font-size: var(--small);
  }

  kbd {
    display: inline-block;
    min-width: 1.5rem;
    padding: 0 0.375rem;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: var(--sunken);
    font: inherit;
    font-size: var(--small);
    text-align: center;
  }
</style>
