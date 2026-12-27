<script lang="ts">
  import { hex2, hex4 } from "../lib/hex";
  import { listing } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import { rowsIn } from "../lib/rows";

  let { machine }: { machine: Machine } = $props();

  const FEWEST = 7;
  let height = $state(0);
  let first: number | null = null;

  const view = $derived.by(() => {
    machine.steady;
    const { c64, names, heat } = machine;
    const at = c64.currentInstruction();
    const lines = listing(c64, names, at, rowsIn(height, FEWEST), first);
    first = lines[0].address;
    return {
      where: names.whereIs(at, c64.regions()),
      lines: lines.map((line) => ({ ...line, now: line.address === at, ran: heat.fetches[line.address] })),
    };
  });
</script>

<section class="panel" aria-label="Code">
  <div class="heading">
    <h2>Code</h2>
    <p>{view.where}</p>
  </div>
  <ol class="rows" style:--rows={FEWEST} bind:clientHeight={height}>
    {#each view.lines as { address, label, bytes, text, now, ran }, row (row)}
      <li class={{ now }} aria-current={now || undefined}>
        <span class="ran" style:opacity={ran}></span>
        <span class="label">{label}</span>
        <span class="address">{hex4(address)}</span>
        <span class="bytes">{Array.from(bytes, hex2).join(" ")}</span>
        <span class="text">{text}</span>
      </li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--mono);
  }

  li {
    display: grid;
    grid-template-columns: 0.25rem minmax(0, 11rem) 4.5ch 9ch 1fr;
    gap: 0.75rem;
    height: var(--row);
    padding-right: 0.5rem;
    border-radius: 6px;
    line-height: var(--row);
    white-space: nowrap;
  }

  .ran {
    align-self: stretch;
    margin: 2px 0;
    border-radius: 2px;
    background: var(--ran);
  }

  .label,
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .label {
    color: var(--ran);
    font-weight: 600;
  }

  .address,
  .bytes {
    color: var(--muted);
  }

  .now {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .now .text {
    font-weight: 600;
  }

  @container (max-width: 32rem) {
    li {
      grid-template-columns: 0.25rem minmax(0, 8.5rem) 4.5ch 1fr;
      gap: 0.5rem;
    }

    .bytes {
      display: none;
    }
  }
</style>
