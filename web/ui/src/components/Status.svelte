<script lang="ts">
  import { describeGoal, describePlace, describeStop } from "../lib/breakpoints";
  import { COMPUTERS } from "../lib/computers";
  import type { Machine } from "../lib/machine.svelte";
  import { SHORTCUTS, type Command } from "../lib/shortcuts";

  let { machine }: { machine: Machine } = $props();

  /** Why it paused by itself, or what a long step is waiting for. */
  const why = $derived.by(() => {
    const { stop, goal } = machine;
    if (goal) return describeGoal(machine, goal);
    // There is a notice about locking up.
    return stop && stop.reason !== "jammed" ? describeStop(machine, stop) : "";
  });
  const state = $derived(machine.running ? "Running" : `Paused at ${describePlace(machine, machine.look.at)}`);
  const beam = $derived.by(() => {
    machine.steady;
    const { nes } = machine;
    if (nes) return `Beam: line ${nes.ppu.line}, dot ${nes.ppu.dot}`;
    const { line, cycle } = machine.c64.vic;
    return `Beam: line ${line}, cycle ${cycle}`;
  });
  const cycles = $derived.by(() => {
    machine.steady;
    return machine.computer.cpu.cycles.toLocaleString("en");
  });

  /** The keys worth knowing first. The Keys button lists them all. */
  const HINTS: [Command, string][] = [["run", "pause or resume"], ["instruction", "step"], ["over", "over"], ["back", "back"]];
  const hints = [
    ...HINTS.map(([command, does]) => ({ does, key: SHORTCUTS.find((it) => it.command === command)!.anywhere! })),
    { key: "X", does: "what uses it" },
  ];
</script>

<section aria-label="Status">
  <span class="why" role="status" title={why || undefined}>{why}</span>
  {#if !why}<span class="state">{state}</span>{/if}
  <span class="drawing" title="Where the {COMPUTERS[machine.nes ? "nes" : "c64"].name} is drawing the picture">{beam}</span>
  <span>{cycles} cycles</span>
  <span class="keys">
    {#each hints as { key, does } (key)}<span><kbd>{key}</kbd> {does}</span>{/each}
  </span>
</section>

<style>
  section {
    display: flex;
    flex: none;
    align-items: center;
    gap: 0 1.375rem;
    min-width: 0;
    min-height: 1.75rem;
    padding: 0 0.75rem;
    overflow: hidden;
    color: var(--muted);
    font-size: 0.8125rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .why,
  .state {
    overflow: hidden;
    color: var(--text);
    font-weight: 600;
    text-overflow: ellipsis;
  }

  /* Still there, so that screen readers notice when it fills. */
  .why:empty {
    margin-right: -1.375rem;
  }

  /* As wide as it gets, so that what follows stays put. */
  .drawing {
    flex: none;
    min-width: 11.5rem;
  }

  .keys {
    display: flex;
    gap: 1rem;
    margin-left: auto;
  }

  kbd {
    padding: 0 0.25rem;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: var(--surface);
    color: var(--text);
    font: 0.75rem var(--mono);
  }

  @media (max-width: 75rem) {
    .keys {
      display: none;
    }
  }

  @media (hover: none) and (pointer: coarse) {
    .keys {
      display: none;
    }
  }

  /* By itself, each part has its own line, so that a longer number moves nothing. */
  :global(main:not(.wide)) section {
    display: grid;
    padding: 0.375rem 1.125rem;
    white-space: normal;
  }

  :global(main:not(.wide)) .why:empty {
    margin: 0;
  }

  /* There is often this much to say. */
  :global(main:not(.wide)) :is(.why:not(:empty), .state) {
    min-height: 2lh;
  }
</style>
