<script lang="ts">
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowsIn } from "../lib/rows";
  import { lastInstructions } from "../lib/trail";
  import Assembly from "./Assembly.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 3;
  let height = $state(0);

  const lines = $derived.by(() => {
    machine.steady;
    return lastInstructions(machine, rowsIn(height, FEWEST));
  });
</script>

<section class="panel" aria-label="Just ran">
  <div class="heading">
    <h2 data-explain="debugger/ran">Just ran</h2>
    <p>Newest last</p>
  </div>
  <ol class="rows" aria-label="Last instructions" style:--rows={FEWEST} bind:clientHeight={height}>
    {#each lines as { address, text, ran }, index (index)}
      <li>
        <button data-line={address} data-ran={JSON.stringify(ran)} data-explain="instruction" data-does="Click to show it in the code" onclick={() => page.goToCode(address)}>
          <span class="address">{hex4(address)}</span> <Assembly {text} />
        </button>
      </li>
    {:else}
      <li class="what">Nothing has run yet.</li>
    {/each}
  </ol>
</section>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    justify-content: start;
    gap: 0.75rem;
    width: 100%;
    min-height: 0;
    height: var(--row);
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    font-family: var(--mono);
    font-size: var(--small);
    white-space: nowrap;
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .what,
  .address {
    color: var(--muted);
  }
</style>
