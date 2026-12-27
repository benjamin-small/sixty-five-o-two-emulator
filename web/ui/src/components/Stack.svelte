<script lang="ts">
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import { rowsIn } from "../lib/rows";
  import { stackEntries } from "../lib/stack";

  let { machine }: { machine: Machine } = $props();

  const FEWEST = 5;
  let height = $state(0);

  const entries = $derived.by(() => {
    machine.steady;
    return stackEntries(machine.c64, machine.names, rowsIn(height, FEWEST));
  });
  const size = $derived.by(() => {
    machine.steady;
    return 0xff - machine.c64.cpu.sp;
  });
</script>

<section class="panel" aria-label="Stack">
  <div class="heading">
    <h2>Stack</h2>
    <p>{size} {size === 1 ? "byte" : "bytes"}, latest first</p>
  </div>
  <ol class="rows" style:--rows={FEWEST} bind:clientHeight={height}>
    {#each entries as { address, value, returnsTo } (address)}
      <li>
        <span class="address">{hex4(address)}</span>
        <span>{hex2(value)}</span>
        {#if returnsTo}
          <span class="note" title="JSR left these two bytes, so that RTS can go back to {hex4(returnsTo.address)}">
            back to {returnsTo.where || hex4(returnsTo.address)}
          </span>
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
