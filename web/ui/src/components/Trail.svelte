<script lang="ts">
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowsIn } from "../lib/rows";
  import { howItGotHere, lastInstructions } from "../lib/trail";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 4;
  let height = $state(0);

  const steps = $derived.by(() => {
    machine.steady;
    return howItGotHere(machine);
  });
  const ran = $derived.by(() => {
    machine.steady;
    return lastInstructions(machine, rowsIn(height, FEWEST));
  });
</script>

<section class="panel" aria-label="How it got here">
  <div class="heading"><h2>How it got here</h2></div>
  <!-- A program can call itself, so the same step can be there twice. -->
  <ol class="calls scrolls" aria-label="Calls, latest first">
    {#each steps as { address, where, what }, index (index)}
      <li>
        <button class={{ now: index === 0 }} title="Show it in the code" onclick={() => page.goToCode(address)}>
          <span class="where">{where}</span> <span class="what">{what}</span>
        </button>
      </li>
    {/each}
  </ol>
  <h3 id="ran">Last instructions</h3>
  <ol class="rows" style:--rows={FEWEST} bind:clientHeight={height} aria-labelledby="ran">
    {#each ran as { address, text }, index (index)}
      <li>
        <button title="Show it in the code" onclick={() => page.goToCode(address)}>
          <span class="address">{hex4(address)}</span> <span>{text}</span>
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

  .calls {
    flex: 2 1 0;
    min-height: calc(3 * var(--row));
  }

  h3 {
    margin: 0.375rem 0 0;
    color: var(--muted);
    font-size: var(--small);
    font-weight: 600;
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

  .where {
    font-weight: 600;
  }

  .now .where {
    color: var(--accent);
  }

  .what,
  .address {
    color: var(--muted);
  }

  .what {
    overflow: hidden;
    font-family: var(--sans);
    text-overflow: ellipsis;
  }

  @media (any-pointer: coarse) {
    .calls button {
      height: 2rem;
    }
  }
</style>
