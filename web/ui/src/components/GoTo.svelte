<script lang="ts">
  import { readRange } from "../lib/breakpoints";
  import type { Machine } from "../lib/machine.svelte";

  interface Props {
    machine: Machine;
    /** What the box is for, for a screen reader. */
    label: string;
    onplace: (address: number, bank: number | null) => void;
    /** What Escape does in it, if anything. */
    onleave?: () => void;
  }

  let { machine, label, onplace, onleave }: Props = $props();

  const id = $props.id();
  let wanted = $state("");
  let lost = $state(false);
  let box: HTMLInputElement;

  export function focus() {
    box.focus();
  }

  function go() {
    try {
      const { first, bank = null } = readRange(machine.names, wanted);
      onplace(first, bank);
      wanted = "";
    } catch {
      lost = true;
    }
  }
</script>

<form
  onsubmit={(event) => {
    event.preventDefault();
    go();
  }}
>
  <input
    class="small"
    bind:this={box}
    list="{id}-names"
    bind:value={wanted}
    oninput={() => (lost = false)}
    onkeydown={(event) => {
      if (event.key === "Escape" && onleave) onleave();
      // Safari would spend the first Enter on closing the suggestions.
      else if (event.key === "Enter") go();
      else return;
      event.preventDefault();
    }}
    aria-label={label}
    aria-invalid={lost}
    aria-describedby={lost ? `${id}-lost` : undefined}
    placeholder="Name or address"
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
  />
  <datalist id="{id}-names">
    {#each machine.names.all() as name (name)}<option value={name}></option>{/each}
  </datalist>
  <button class="small">Go</button>
  {#if lost}
    <p id="{id}-lost" role="alert">
      Type an address from 0 to FFFF{machine.program ? `, or one of ${machine.title}'s names such as start` : ""}.
    </p>
  {/if}
</form>

<style>
  form {
    position: relative;
    display: flex;
    gap: 0.375rem;
    min-width: 0;
  }

  input {
    flex: 1 1 9rem;
    width: 9rem;
  }

  /* Over what is below, so that nothing moves. */
  p {
    position: absolute;
    z-index: 2;
    top: calc(100% + 0.375rem);
    left: 0;
    width: max-content;
    max-width: min(20rem, 70vw);
    padding: 0.375rem 0.625rem;
    border: 1px solid var(--stop);
    border-radius: 7px;
    background: var(--surface);
    box-shadow: var(--shadow);
    color: var(--text);
  }
</style>
