<script lang="ts">
  import { describeGoal, describeStop } from "../lib/breakpoints";
  import { describeWait } from "../lib/computers";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import Flags from "./Flags.svelte";
  import RegisterList from "./RegisterList.svelte";

  let { machine }: { machine: Machine } = $props();

  const last = $derived(machine.look.last);
  /** Why it paused by itself, or what a long step is waiting for. */
  const why = $derived.by(() => {
    const { stop, goal } = machine;
    if (goal) return describeGoal(machine, goal);
    // There is a notice about locking up.
    return stop && stop.reason !== "jammed" ? describeStop(machine, stop) : "";
  });
</script>

<div class="fitted">
<section aria-label="Processor">
  <RegisterList {machine} />
  <Flags {machine} />

  <p class="now">
    <span class="where">{machine.look.where}</span>
    <code>{machine.look.instruction}</code>
  </p>

  <p class="cycle" data-testid="cycle">
    <span class="why" role="status">{why}</span>
    {#if why}
      <!-- That says enough. -->
    {:else if !machine.readable}
      Pause or slow down to see what each clock cycle does. Click a value to change it.
    {:else if last}
      <span>Last cycle: {last.is_write ? "wrote" : "read"} <code>{hex2(last.value)}</code>
        {last.is_write ? "to" : "from"} <code>{hex4(last.address)}</code></span>
      <span>{last.stalled ? describeWait(machine.computer, last) : last.purpose}</span>
    {/if}
  </p>
</section>
</div>

<style>
  /* It fits itself to its box, which differs from view to view. */
  .fitted {
    container-type: inline-size;
  }

  section {
    display: grid;
    grid-template-columns: auto auto 1fr;
    align-items: center;
    gap: 0.375rem 1.75rem;
    padding: 0.75rem 1.125rem;
  }

  /* These change many times a second, so nothing may move when they do. */
  .now {
    display: flex;
    gap: 0.875rem;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .where {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  code {
    font-family: var(--mono);
  }

  .now code {
    flex: none;
    width: 11ch;
    margin-left: auto;
  }

  .cycle {
    display: flex;
    flex-wrap: wrap;
    grid-column: 1 / -1;
    gap: 0 1.25rem;
    min-height: 1.5em;
    color: var(--muted);
    font-size: var(--small);
  }

  .why {
    color: var(--text);
    font-weight: 600;
  }

  /* Still there, so that screen readers notice when it fills. */
  .why:empty {
    margin-right: -1.25rem;
  }

  .cycle code {
    color: var(--text);
  }

  @container (max-width: 50rem) {
    section {
      grid-template-columns: 1fr;
    }

    section :global(dl) {
      --register: 1.125rem;
      justify-content: space-between;
      gap: 0.5rem;
    }

    .cycle {
      min-height: 3em;
      align-content: start;
    }
  }
</style>
