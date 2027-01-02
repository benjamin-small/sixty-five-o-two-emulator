<script lang="ts">
  import type { Page } from "../lib/page.svelte";
  import type { PcMachine } from "../lib/pc.svelte";

  let { machine, page }: { machine: PcMachine; page: Page } = $props();

  const requests = $derived.by(() => {
    machine.steady;
    return machine.panels.requests();
  });
</script>

<section class="panel" aria-label="Requests">
  <div class="heading">
    <h2 data-explain="debugger/requests">Requests</h2>
    <p>Latest first</p>
  </div>
  <!-- The program can ask for the same twice. -->
  <ol class="scrolls">
    {#each requests as { address, segment, where, interrupt, number, name, asked, result, times, pauses }, index (index)}
      <li>
        <button class="from" data-explain="debugger/requests" data-does="Click to show it in the code" onclick={() => (machine.panels.remember(address, segment), page.goToCode(address))}>{where}</button>
        <span class="what">
          <span class="asked">{asked}</span>
          <span class="result">{result}{#if times}, {times}{/if}</span>
        </span>
        <button
          class="small"
          data-explain="debugger/breakpoint"
          aria-pressed={pauses}
          aria-label="Pause before {name}"
          onclick={() => machine.toggleRequest(interrupt, number)}>Pause before</button>
      </li>
    {:else}
      <li class="none">The program has asked for nothing yet.</li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
    font-size: var(--small);
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 10ch minmax(0, 1fr) auto;
    align-items: center;
    gap: 0 0.75rem;
    min-height: 2rem;
    padding: 0.1875rem 0;
  }

  .small {
    min-height: 1.5rem;
    padding: 0 0.5rem;
    border-radius: 6px;
    font-size: inherit;
  }

  .small[aria-pressed="true"] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 15%, var(--surface));
  }

  @media (any-pointer: coarse) {
    .small {
      min-height: 2rem;
    }
  }

  li + li {
    border-top: 1px solid var(--line);
  }

  .from {
    justify-content: start;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    font-family: var(--mono);
    font-size: inherit;
  }

  .from:hover {
    background: none;
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  .what {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1rem;
    min-width: 0;
    line-height: 1.3;
  }

  .asked {
    overflow-wrap: anywhere;
  }

  .result,
  .none {
    color: var(--muted);
  }

  .none {
    display: block;
  }
</style>
