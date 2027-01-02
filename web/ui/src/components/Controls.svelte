<script lang="ts">
  import { setting } from "../lib/explaining.svelte";
  import type { Machine } from "../lib/machine.svelte";
  import type { PcMachine } from "../lib/pc.svelte";
  import { act, ariaKey, keyFor, NOTHING_BACK, type Command } from "../lib/shortcuts";
  import { describeSpeed, positionOf, SLIDER_MAX, speedAt } from "../lib/speed";

  interface Props {
    machine: Machine | PcMachine;
    /** Whether to offer the steps that go by routines. */
    routines: boolean;
    /** Whether they are in the bar of a window, with other buttons. */
    inBar?: boolean;
    /** Show what the keys are. */
    onkeys: () => void;
  }

  let { machine, routines, inBar = false, onkeys }: Props = $props();

  const STEPS: { name: string; command: Command; byRoutine?: true }[] = [
    { name: "Cycle", command: "cycle" },
    { name: "Instruction", command: "instruction" },
    { name: "Over", command: "over", byRoutine: true },
    { name: "Out", command: "out", byRoutine: true },
    { name: "Frame", command: "frame" },
  ];

  const id = $props.id();
  const shown = $derived(
    STEPS.filter(({ command, byRoutine }) => (byRoutine ? routines : (machine.steps as Command[]).includes(command))),
  );

  const { sound } = $derived(machine);
  const speed = $derived(describeSpeed(machine.speed, machine.realTime));
</script>

<section class={{ inBar }} aria-label="Speed and stepping">
  <div class="group">
    <button
      class="run"
      data-explain="debugger/run"
      data-does={machine.lockedUp ? "It can't go on from here. Go back or restart" : `Its key is ${keyFor("run")}`}
      aria-keyshortcuts={ariaKey("run")}
      onclick={() => act(machine, "run")}
      aria-disabled={machine.lockedUp}>
      {machine.running ? "Pause" : "Resume"}
    </button>
    <button data-explain="debugger/restart" onclick={() => machine.restart()}>Restart</button>
    {#if machine.voices.length > 0}
      <!-- Pressing it with a mouse leaves the keys with the game. -->
      <button
        class={["sound", { on: sound.on && !sound.problem }]}
        data-explain="debugger/sound-switch"
        data-does={sound.problem ? "Click to try again" : sound.on ? "Click for silence" : "Click to hear the game"}
        onmousedown={(event) => event.preventDefault()}
        onclick={() => sound.toggle()}>
        {sound.problem ? "No sound" : sound.on ? "Sound on" : "Sound off"}
      </button>
    {/if}
  </div>

  <div class="group" role="group" aria-labelledby="step">
    <span id="step">Step</span>
    {#if routines}
      <!-- Not disabled, or nobody could find out why. -->
      <button
        data-explain="debugger/back"
        data-does={machine.canGoBack ? `Its key is ${keyFor("back")}` : NOTHING_BACK}
        aria-keyshortcuts={ariaKey("back")}
        aria-disabled={!machine.canGoBack}
        onclick={() => act(machine, "back")}>Back</button>
    {/if}
    {#each shown as { name, command } (name)}
      <button data-explain="debugger/{command}" data-does="Its key is {keyFor(command)}" aria-keyshortcuts={ariaKey(command)} onclick={() => act(machine, command)}>{name}</button>
    {/each}
  </div>

  {#if "speeds" in machine}
    <div class="named">
      <label for="{id}-speed">Speed</label>
      <select id="{id}-speed" value={machine.speed} onchange={(event) => machine.setSpeed(Number(event.currentTarget.value))}>
        {#each machine.speeds as { name, cycles } (cycles)}<option value={cycles}>{name}</option>{/each}
      </select>
    </div>
  {:else}
    <div class="speed" data-explain="debugger/speed">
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
  {/if}

  <!-- For fingers, which can't point without pressing. -->
  <!-- While it is on, a tap here has to turn it off, and not explain it. -->
  <button
    class="explain"
    data-explain={setting.onTapping ? undefined : "debugger/explain"}
    aria-pressed={setting.onTapping}
    aria-describedby="explain-how"
    onclick={() => (setting.onTapping = !setting.onTapping)}>Explain</button>
  <span class="unseen" id="explain-how">Then tap what you want explained</span>
  <button class="keys" data-explain="debugger/keys" onclick={onkeys} aria-haspopup="dialog">Keys</button>
</section>

<style>
  section {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1.5rem;
    padding: 0.75rem 1.125rem;
  }

  .group {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .group span,
  .named label,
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

  /* The same whatever it says, so that nothing moves. */
  .sound {
    min-width: 6.25rem;
  }

  .sound.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 15%, var(--surface));
  }

  .run:hover {
    background: color-mix(in srgb, var(--accent) 88%, var(--text));
  }

  .run[aria-disabled="true"] {
    opacity: 0.5;
    cursor: default;
  }

  .speed {
    display: grid;
    flex: 1 1 13.5rem;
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

  .named {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    gap: 0.5rem;
  }

  select {
    min-height: 2.5rem;
    padding: 0 0.5rem;
    border: 1px solid var(--line);
    border-radius: var(--button-radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  .inBar {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 0.375rem 0.625rem;
    width: auto;
    padding: 0;
    border: 0;
    background: none;
    box-shadow: none;
  }

  .inBar .group {
    gap: 0.25rem;
  }

  .inBar .group button {
    padding-inline: 0.5rem;
  }

  .inBar .run {
    width: 4.75rem;
  }

  .inBar .sound {
    min-width: 5rem;
  }

  .inBar .speed {
    display: flex;
    flex: 0 1 17.5rem;
    align-items: center;
    gap: 0.5rem;
  }

  .inBar .keys {
    margin-left: auto;
  }

  .explain {
    display: none;
  }

  .explain[aria-pressed="true"] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 15%, var(--surface));
  }

  @media (any-pointer: coarse) {
    .explain {
      display: inline-flex;
    }

    .inBar .explain {
      margin-left: auto;
    }

    .inBar .explain ~ .keys {
      margin-left: 0;
    }
  }

  .inBar input {
    flex: 1;
    order: 1;
    min-width: 4rem;
  }

  /* As wide as anything it says, so that the slider stays where it is under a mouse. */
  .inBar output {
    order: 2;
    min-width: 9.75rem;
    text-align: left;
    white-space: nowrap;
  }

  /* A phone or tablet has none, as a rule. */
  @media (hover: none) and (pointer: coarse) {
    .keys {
      display: none;
    }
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
