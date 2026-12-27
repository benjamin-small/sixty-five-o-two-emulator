<script lang="ts">
  import type { Machine, Step } from "../lib/machine.svelte";
  import { describeSpeed, positionOf, SLIDER_MAX, speedAt } from "../lib/speed";

  let { machine }: { machine: Machine } = $props();

  const STEPS: { step: Step; name: string; meaning: string }[] = [
    { step: "cycle", name: "Cycle", meaning: "One tick of the clock: one read or write" },
    { step: "instruction", name: "Instruction", meaning: "One instruction, 2 to 8 cycles" },
    { step: "frame", name: "Frame", meaning: "Until the picture is finished" },
  ];

  const speed = $derived(describeSpeed(machine.speed, machine.realTime));
</script>

<section aria-label="Speed and stepping">
  <div class="group">
    <button class="run" onclick={() => (machine.running ? machine.pause() : machine.resume())} disabled={machine.lockedUp}>
      {machine.running ? "Pause" : "Resume"}
    </button>
    <button onclick={() => machine.restart()}>Restart</button>
  </div>

  <div class="group" role="group" aria-labelledby="step">
    <span id="step">Step one</span>
    {#each STEPS as { step, name, meaning } (step)}
      <button title={meaning} onclick={() => machine.step(step)}>{name}</button>
    {/each}
  </div>

  <div class="speed">
    <label for="speed">Speed</label>
    <output for="speed">{speed}</output>
    <input
      id="speed"
      type="range"
      min="0"
      max={SLIDER_MAX}
      value={positionOf(machine.speed, machine.realTime)}
      oninput={(event) => (machine.speed = speedAt(event.currentTarget.valueAsNumber, machine.realTime))}
      aria-valuetext={speed}
    />
  </div>
</section>

<style>
  section {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1.75rem;
    padding: 0.75rem 1.125rem;
  }

  .group {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .group span,
  .speed label,
  output {
    color: var(--muted);
    font-size: var(--small);
  }

  .run {
    width: 5.5rem;
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }

  .run:hover {
    background: color-mix(in srgb, var(--accent) 88%, var(--text));
  }

  .run:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .speed {
    display: grid;
    flex: 1 1 14rem;
    grid-template-columns: auto 1fr;
    line-height: 1.25rem;
  }

  input {
    grid-column: 1 / -1;
    width: 100%;
    height: 1.25rem;
    margin: 0;
    accent-color: var(--accent);
  }

  output {
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  @media (max-width: 30rem) {
    .group span {
      flex-basis: 100%;
    }

    .group {
      flex-wrap: wrap;
      width: 100%;
    }

    .group button {
      flex: 1 1 auto;
    }

    input {
      height: 2.5rem;
    }
  }
</style>
