<script lang="ts">
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { howItGotHere } from "../lib/trail";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const steps = $derived.by(() => {
    machine.steady;
    return howItGotHere(machine);
  });
</script>

<section class="panel" aria-label="Calls">
  <div class="heading"><h2 data-explain="debugger/calls">Calls</h2></div>
  <!-- A program can call itself, so the same step can be there twice. -->
  <ol class="calls scrolls" aria-label="Calls, latest first">
    {#each steps as { address, where, what }, index (index)}
      <li>
        <button class={{ now: index === 0 }} data-line={address} data-explain="instruction" data-does="Click to show it in the code" onclick={() => page.goToCode(address)}>
          <span class="where">{where}</span> <span class="what">{what}</span>
        </button>
      </li>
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

  .where {
    font-weight: 600;
  }

  .now .where {
    color: var(--accent);
  }

  .what {
    color: var(--muted);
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
