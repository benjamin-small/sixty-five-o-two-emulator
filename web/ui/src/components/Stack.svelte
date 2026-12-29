<script lang="ts">
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { stackEntries } from "../lib/stack";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const ALL = 0x100;

  const entries = $derived.by(() => {
    machine.steady;
    return stackEntries(machine.computer, machine.names, ALL);
  });
  const size = $derived.by(() => {
    machine.steady;
    return 0xff - machine.computer.cpu.sp;
  });
</script>

<section class="panel" aria-label="Stack">
  <div class="heading">
    <h2>Stack</h2>
    <p>{size} {size === 1 ? "byte" : "bytes"}, latest first</p>
  </div>
  <ol class="scrolls">
    {#each entries as { address, value, returnsTo, isFlags } (address)}
      <li>
        <span class="address">{hex4(address)}</span>
        <span>{hex2(value)}</span>
        {#if returnsTo}
          <button title="A call left these two bytes, to go back to. Show it in the code"
            onclick={() => page.goToCode(returnsTo.address)}>
            back to {returnsTo.where || hex4(returnsTo.address)} at {hex4(returnsTo.address)}
          </button>
        {:else if isFlags}
          <span class="note">the flags from before the interrupt</span>
        {/if}
      </li>
    {:else}
      <li class="none">Empty.</li>
    {/each}
  </ol>
</section>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 6ch 4ch 1fr;
    height: var(--row);
    font-family: var(--mono);
    line-height: var(--row);
    white-space: nowrap;
  }

  button {
    justify-content: start;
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

  .note,
  .none {
    overflow: hidden;
    font-family: var(--sans);
    text-overflow: ellipsis;
  }

  .none {
    display: block;
  }
</style>
