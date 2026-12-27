<script lang="ts">
  import type { Way } from "../lib/input";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  let pad: HTMLDivElement;
  let pushed: Way | null = $state(null);

  const cycles = () => machine.c64.cpu.cycles;

  function push(way: Way | null) {
    if (way === pushed) return;
    if (pushed) machine.input.letGo(pushed, cycles());
    if (way) machine.input.push(way, cycles());
    pushed = way;
  }

  /** Which way a thumb is from the middle, so that it can slide around. */
  function wayTo(event: PointerEvent): Way | null {
    const { left, top, width, height } = pad.getBoundingClientRect();
    const x = event.clientX - left - width / 2;
    const y = event.clientY - top - height / 2;
    if (Math.hypot(x, y) < width / 10) return pushed;
    if (Math.abs(x) > Math.abs(y)) return x < 0 ? "left" : "right";
    return y < 0 ? "up" : "down";
  }

  function byKey(way: Way, down: boolean) {
    return (event: KeyboardEvent) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      if (event.repeat) return;
      if (down) machine.input.push(way, cycles());
      else machine.input.letGo(way, cycles());
    };
  }

  /** Screen readers press a button by sending only a click. */
  function tap(way: Way) {
    machine.input.push(way, cycles());
    machine.input.letGo(way, cycles());
  }

  let touchedFire = false;

  const WAYS: { way: Way; name: string; turn: number }[] = [
    { way: "up", name: "Up", turn: 0 },
    { way: "left", name: "Left", turn: 270 },
    { way: "right", name: "Right", turn: 90 },
    { way: "down", name: "Down", turn: 180 },
  ];
</script>

<!-- Touching these leaves the screen focused, so that its keys still work. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<div class="touch" role="group" aria-label="Joystick" onmousedown={(event) => event.preventDefault()}>
  <!-- The buttons inside work by keyboard; this follows a sliding thumb. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="pad"
    bind:this={pad}
    onpointerdown={(event) => {
      pad.setPointerCapture(event.pointerId);
      push(wayTo(event));
    }}
    onpointermove={(event) => {
      if (pad.hasPointerCapture(event.pointerId)) push(wayTo(event));
    }}
    onpointerup={() => push(null)}
    onpointercancel={() => push(null)}
  >
    {#each WAYS as { way, name, turn } (way)}
      <button
        class={[way, { pushed: pushed === way }]}
        aria-label={name}
        onclick={() => tap(way)}
        onkeydown={byKey(way, true)}
        onkeyup={byKey(way, false)}
      >
        <svg viewBox="0 0 24 24" width="28" height="28" aria-hidden="true" style:rotate="{turn}deg">
          <path d="m6 14 6-6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
    {/each}
  </div>
  <button
    class="fire"
    onpointerdown={(event) => {
      event.currentTarget.setPointerCapture(event.pointerId);
      touchedFire = true;
      machine.input.push("fire", cycles());
    }}
    onclick={() => {
      if (!touchedFire) tap("fire");
      touchedFire = false;
    }}
    onpointerup={() => machine.input.letGo("fire", cycles())}
    onpointercancel={() => {
      touchedFire = false;
      machine.input.letGo("fire", cycles());
    }}
    onkeydown={byKey("fire", true)}
    onkeyup={byKey("fire", false)}
  >
    Fire
  </button>
</div>

<style>
  .touch {
    display: none;
    align-items: center;
    justify-content: space-between;
    padding: 0.875rem 0.5rem 0.25rem;
    user-select: none;
    -webkit-user-select: none;
    touch-action: none;
  }

  @media (any-pointer: coarse) {
    .touch {
      display: flex;
    }
  }

  /* A phone on its side: see Screen.svelte, which places these. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .touch {
      display: contents;
    }

    .pad {
      grid-column: 1;
    }

    .fire {
      grid-column: 3;
    }
  }

  .pad {
    display: grid;
    grid-template:
      ". up ." 3.25rem
      "left . right" 3.25rem
      ". down ." 3.25rem / 3.25rem 3.25rem 3.25rem;
    touch-action: none;
  }

  .pad button {
    padding: 0;
    /* The pad works out which way the thumb is. */
    pointer-events: none;
  }

  .up {
    grid-area: up;
  }
  .down {
    grid-area: down;
  }
  .left {
    grid-area: left;
  }
  .right {
    grid-area: right;
  }

  .pushed,
  .fire:active {
    background: var(--accent);
    color: var(--on-accent);
  }

  .fire {
    width: 6rem;
    height: 6rem;
    border-radius: 50%;
    touch-action: none;
  }
</style>
