<script lang="ts">
  import type { Shown } from "../lib/panels";

  let { machine }: { machine: Shown } = $props();

  /** How many lines the longest words need, from this many pixels up. A test tries them all. */
  const LINES = [
    { from: 860, next: 2, last: 1 },
    { from: 600, next: 3, last: 1 },
    { from: 440, next: 4, last: 1 },
    { from: 0, next: 6, last: 2 },
  ];
  let width = $state(LINES[0].from);
  const lines = $derived(LINES.find(({ from }) => width >= from)!);

  const shows = $derived(machine.readable);
  const next = $derived.by(() => {
    // Whenever it moves, or someone changes something.
    machine.look;
    machine.steady;
    return shows ? machine.panels.next() : null;
  });
  const { hasCycles } = $derived(machine.panels);
  const last = $derived.by(() => {
    machine.look;
    return shows && hasCycles ? machine.panels.lastCycle() : null;
  });
</script>

<section aria-label="What happens next" style:--next={lines.next} style:--last={hasCycles ? lines.last : 0} bind:clientWidth={width}>
  <p class="next" data-explain="debugger/next">
    {#if next}
      <span class="what">{next.begun ? "Now" : "Next"}: {#if next.code}<code>{next.code}</code>{/if}</span>
      <!-- The spaces are for screen readers, and for copying. -->
      {#each next.says as words, index (index)}{" "}<span>{words}</span>{/each}
    {:else}
      <span class="muted">Running. Pause to see what the next instruction will do.</span>
    {/if}
  </p>
  {#if hasCycles}
  <p class="last muted" data-explain="debugger/cycle" data-testid="cycle">
    {#if last}
      <span>Last cycle: {last.did} <code>{last.value}</code> {last.way} <code>{last.address}</code></span>
      <span>{last.why}</span>
    {:else}
      Slowed down enough, it also shows what each clock cycle does.
    {/if}
  </p>
  {/if}
</section>

<style>
  /* Always the same height, so that nothing around it moves. */
  section {
    --line-height: 1.25rem;
    flex: none;
    height: calc((var(--next) + var(--last)) * var(--line-height) + 0.75rem);
    padding: 0.375rem calc(0.75rem + var(--corner, 0px)) 0.375rem 0.75rem;
    overflow: hidden;
    background: var(--sunken);
    font-size: var(--small);
    line-height: var(--line-height);
  }

  p {
    height: calc(var(--last) * var(--line-height));
    overflow: hidden;
  }

  .next {
    height: calc(var(--next) * var(--line-height));
  }

  p > span:not(:last-child) {
    margin-right: 0.875rem;
  }

  .what {
    font-weight: 600;
  }

  .muted {
    color: var(--muted);
  }

  /* Or its line would be a little higher than the others. */
  code {
    font-family: var(--mono);
    line-height: 1;
  }

  .last code {
    color: var(--text);
  }

  @media (max-width: 40rem) {
    section {
      padding-inline: 1.125rem;
    }
  }
</style>
