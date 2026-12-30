<script lang="ts">
  import { describeCycle, describeNext } from "../lib/ahead";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  /** Narrower than this, in pixels, the words need more lines. */
  const ROOM_FOR_TWO_LINES = 544;
  let width = $state(ROOM_FOR_TWO_LINES);

  const shows = $derived(machine.readable);
  const next = $derived.by(() => {
    // Whenever it moves, or someone changes something.
    machine.look;
    machine.steady;
    return shows ? describeNext(machine) : null;
  });
  const last = $derived(shows && machine.look.last ? describeCycle(machine, machine.look.last) : null);
</script>

<section class={{ narrow: width < ROOM_FOR_TWO_LINES }} aria-label="What happens next" bind:clientWidth={width}>
  <p class="next">
    {#if next}
      <span class="what">{next.begun ? "Now" : "Next"}: {#if next.code}<code>{next.code}</code>{/if}</span>
      {#each next.says as words, index (index)}<span>{words}</span> {/each}
    {:else}
      <span class="muted">Running. Pause to see what the next instruction will do.</span>
    {/if}
  </p>
  <p class="last muted" data-testid="cycle">
    {#if last}
      <span>Last cycle: {last.did} <code>{last.value}</code> {last.way} <code>{last.address}</code></span>
      <span>{last.why}</span>
    {:else}
      Slowed down enough, it also shows what each clock cycle does.
    {/if}
  </p>
</section>

<style>
  /* Always the same height, so that nothing around it moves. */
  section {
    --line-height: 1.25rem;
    --lines: 2;
    flex: none;
    height: calc((var(--lines) + 1) * var(--line-height) + 0.75rem);
    padding: 0.375rem 0.75rem;
    overflow: hidden;
    background: var(--sunken);
    font-size: var(--small);
    line-height: var(--line-height);
  }

  p {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1.25rem;
  }

  .next {
    align-content: start;
    height: calc(var(--lines) * var(--line-height));
    overflow: hidden;
  }

  .last {
    height: var(--line-height);
    overflow: hidden;
  }

  .what {
    font-weight: 600;
  }

  .muted {
    color: var(--muted);
  }

  code {
    font-family: var(--mono);
  }

  .last code {
    color: var(--text);
  }

  .narrow {
    --lines: 3;
  }

  @media (max-width: 40rem) {
    section {
      --lines: 4;
      padding-inline: 1.125rem;
    }
  }
</style>
