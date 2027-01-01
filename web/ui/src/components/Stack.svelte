<script lang="ts">
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { stackEntries } from "../lib/stack";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const ALL = 0x100;

  /** One for each byte, or for both bytes of a return address. */
  const entries = $derived.by(() => {
    machine.steady;
    const bytes = stackEntries(machine.computer, machine.names, ALL);
    return bytes.flatMap(({ value, ...entry }, index) => {
      if (bytes[index - 1]?.returnsTo) return [];
      const both = entry.returnsTo ? [value, bytes[index + 1].value] : [value];
      return { ...entry, values: both.map(hex2).join(" ") };
    });
  });
  const size = $derived.by(() => {
    machine.steady;
    return 0xff - machine.computer.cpu.sp;
  });
</script>

<section class="panel" aria-label="Stack">
  <div class="heading">
    <h2 data-explain="debugger/stack">Stack</h2>
    <p class="size">{size} {size === 1 ? "byte" : "bytes"}<span class="order">, latest first</span></p>
  </div>
  <ol class="scrolls">
    {#each entries as { address, values, returnsTo, isFlags } (address)}
      <li>
        <span class="address" data-explain="byte" data-at={address} data-explain-row>{hex4(address)}</span>
        <span data-explain="byte" data-at={address} data-explain-row>{values}</span>
        {#if returnsTo}
          <button data-explain="debugger/return" data-explain-row data-does="Click to show it in the code"
            onclick={() => page.goToCode(returnsTo.address)}>
            <span class="note">back to</span> {machine.names.offset(returnsTo.address) || hex4(returnsTo.address)}
          </button>
        {:else if isFlags}
          <span class="note" data-explain="register/p" data-explain-row>the flags from before the interrupt</span>
        {/if}
      </li>
    {:else}
      <li class="none">Empty.</li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  /* Beside the tabs, which leave room for it. */
  :global(.window [role="tabpanel"]) .heading {
    position: absolute;
    top: 0;
    right: calc(0.75rem + var(--corner, 0px));
    margin: 0;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 6ch 7ch minmax(0, 1fr);
    height: var(--row);
    font-family: var(--mono);
    line-height: var(--row);
    white-space: nowrap;
  }

  button {
    justify-content: start;
    overflow: hidden;
    color: var(--ran);
    font-weight: 600;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    font-size: inherit;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 0.2em;
  }

  button:hover {
    background: none;
    text-decoration-color: var(--accent);
  }

  .address,
  .note,
  .none {
    color: var(--muted);
  }

  button .note {
    font-weight: 400;
  }

  .note,
  .none {
    overflow: hidden;
    font-family: var(--sans);
    text-overflow: ellipsis;
  }

  .none {
    display: block;
  }

  /* Its tabs need the room. */
  @container (max-width: 18rem) {
    :global(.window [role="tabpanel"]) .order {
      display: none;
    }
  }

  @container (max-width: 16.5rem) {
    button .note {
      display: none;
    }
  }
</style>
