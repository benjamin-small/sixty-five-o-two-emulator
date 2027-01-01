<script lang="ts">
  import { describeWait } from "../lib/computers";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import { rowsIn } from "../lib/rows";

  let { machine }: { machine: Machine } = $props();

  const FEWEST = 5;
  let height = $state(0);

  // The last row is what happens next.
  const cycles = $derived.by(() => {
    machine.steady;
    return machine.computer.recentCycles(rowsIn(height, FEWEST) - 1).map((cycle) => ({
      ...cycle,
      // Another chip can use the bus while the processor waits.
      ...cycle.other,
      purpose: cycle.stalled ? describeWait(machine.computer, cycle) : cycle.purpose,
    }));
  });
  const next = $derived.by(() => {
    machine.steady;
    return machine.computer.nextAccess();
  });
</script>

<section class="panel" aria-label="Bus">
  <div class="heading">
    <h2 data-explain="debugger/bus">Bus</h2>
    <p>One row for each clock cycle</p>
  </div>
  <div class="rows" style:--rows={FEWEST} bind:clientHeight={height}>
    <table>
      <colgroup><col class="address" /><col class="way" /><col class="value" /><col /></colgroup>
      <thead class="unseen">
        <tr><th>Address</th><th>Direction</th><th>Value</th><th>Purpose</th></tr>
      </thead>
      <tbody>
        {#each cycles as { address, value, is_write, is_opcode_fetch, stalled, purpose }, row (row)}
          <tr class={{ stalled }}>
            <td>{hex4(address)}</td>
            <td class={is_write ? "written" : is_opcode_fetch ? "ran" : "read"}>{is_write ? "write" : "read"}</td>
            <td>{hex2(value)}</td>
            <td class="purpose">{purpose}</td>
          </tr>
        {/each}
        <tr class="next">
          <td>{hex4(next.address)}</td>
          <td>{next.write === null ? "read" : "write"}</td>
          <td>{next.write === null ? "" : hex2(next.write)}</td>
          <td class="purpose">next</td>
        </tr>
      </tbody>
    </table>
  </div>
</section>

<style>
  table {
    width: 100%;
    border-spacing: 0;
    table-layout: fixed;
  }

  tr {
    height: var(--row);
  }

  td {
    overflow: hidden;
    padding: 0;
    font-family: var(--mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .address,
  .way {
    width: 3.75rem;
  }

  .value {
    width: 2.5rem;
  }

  .purpose {
    color: var(--muted);
    font-family: var(--sans);
  }

  .ran {
    color: var(--ran);
  }

  .read {
    color: var(--read);
  }

  .written {
    color: var(--written);
  }

  .stalled td {
    color: var(--muted);
  }

  .next td {
    border-top: 1px solid var(--line);
  }
</style>
