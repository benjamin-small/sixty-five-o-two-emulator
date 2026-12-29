<script lang="ts">
  import type { Button, Way } from "../lib/input";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  let pad: HTMLDivElement;
  type Direction = Exclude<Way, "fire">;

  let pushed: Direction[] = $state.raw([]);
  /** Whether these are an NES controller's buttons, and not a joystick's. */
  const isController = $derived(machine.mode === "controller");
  /** The tangent of 22.5 degrees, so that all eight directions are as wide. */
  const DIAGONAL = 0.414;

  const cycles = () => machine.computer.cpu.cycles;

  function push(what: Way | Button) {
    if (isController) machine.input.pushButton(what as Button, cycles());
    else machine.input.push(what as Way, cycles());
  }

  function letGo(what: Way | Button) {
    if (isController) machine.input.letGoButton(what as Button, cycles());
    else machine.input.letGo(what as Way, cycles());
  }

  function pushOnly(ways: Direction[]) {
    for (const way of pushed) if (!ways.includes(way)) letGo(way);
    for (const way of ways) if (!pushed.includes(way)) push(way);
    pushed = ways;
  }

  /** Which ways a thumb is from the middle, so that it can slide around. */
  function waysTo(event: PointerEvent): Direction[] {
    const { left, top, width, height } = pad.getBoundingClientRect();
    const x = event.clientX - left - width / 2;
    const y = event.clientY - top - height / 2;
    if (Math.hypot(x, y) < width / 10) return pushed;
    const [across, along] = [x < 0 ? "left" : "right", y < 0 ? "up" : "down"] as const;
    const [far, near] = [Math.max(Math.abs(x), Math.abs(y)), Math.min(Math.abs(x), Math.abs(y))];
    // Between two directions, a controller sends both.
    if (isController && near > far * DIAGONAL) return [across, along];
    return [Math.abs(x) > Math.abs(y) ? across : along];
  }

  function byKey(what: Way | Button, down: boolean) {
    return (event: KeyboardEvent) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      if (event.repeat) return;
      if (down) push(what);
      else letGo(what);
    };
  }

  /** Screen readers press a button by sending only a click. */
  function tap(what: Way | Button) {
    push(what);
    letGo(what);
  }

  /** The buttons a finger pressed, whose clicks have had their effect already. */
  const touched = new Set<Way | Button>();

  const WAYS: { way: Direction; name: string; turn: number }[] = [
    { way: "up", name: "Up", turn: 0 },
    { way: "left", name: "Left", turn: 270 },
    { way: "right", name: "Right", turn: 90 },
    { way: "down", name: "Down", turn: 180 },
  ];
</script>

{#snippet button(what: Way | Button, name: string, look = "")}
  <button
    class={["press", look]}
    onpointerdown={(event) => {
      event.currentTarget.setPointerCapture(event.pointerId);
      touched.add(what);
      push(what);
    }}
    onclick={() => {
      if (!touched.delete(what)) tap(what);
    }}
    onpointerup={() => letGo(what)}
    onpointercancel={() => {
      touched.delete(what);
      letGo(what);
    }}
    onkeydown={byKey(what, true)}
    onkeyup={byKey(what, false)}
  >
    {name}
  </button>
{/snippet}

<!-- Touching these leaves the screen focused, so that its keys still work. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<div class="touch" role="group" aria-label={isController ? "Controller" : "Joystick"} onmousedown={(event) => event.preventDefault()}>
  <!-- The buttons inside work by keyboard; this follows a sliding thumb. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="pad"
    bind:this={pad}
    onpointerdown={(event) => {
      pad.setPointerCapture(event.pointerId);
      pushOnly(waysTo(event));
    }}
    onpointermove={(event) => {
      if (pad.hasPointerCapture(event.pointerId)) pushOnly(waysTo(event));
    }}
    onpointerup={() => pushOnly([])}
    onpointercancel={() => pushOnly([])}
  >
    {#each WAYS as { way, name, turn } (way)}
      <button
        class={[way, { pushed: pushed.includes(way) }]}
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
  {#if isController}
    <div class="menu">{@render button("select", "Select")}{@render button("start", "Start")}</div>
    <div class="letters">{@render button("b", "B", "round")}{@render button("a", "A", "round")}</div>
  {:else}
    {@render button("fire", "Fire", "round fire")}
  {/if}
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

    .fire,
    .letters {
      grid-column: 3;
    }

    /* Between the screen and what is said under it. */
    .menu {
      grid-row: 2;
      grid-column: 2;
      justify-content: center;
      padding-top: 0.5rem;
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
  .press:active {
    background: var(--accent);
    color: var(--on-accent);
  }

  .press {
    touch-action: none;
  }

  .round {
    width: 4.5rem;
    height: 4.5rem;
    padding: 0;
    border-radius: 50%;
  }

  .fire {
    width: 6rem;
    height: 6rem;
  }

  .menu,
  .letters {
    display: flex;
    gap: 0.5rem;
  }

  .menu {
    align-self: end;
  }

  .menu .press {
    padding: 0 0.625rem;
    font-size: var(--small);
  }

  /* No room between the others, so below them. */
  @media (max-width: 32rem) {
    .touch {
      flex-wrap: wrap;
      gap: 0.5rem 0;
    }

    .menu {
      order: 1;
      flex: 1 0 100%;
      justify-content: center;
    }
  }

  /* Side by side at a slant, the way a thumb lies. */
  .letters .press:first-child {
    margin-top: 2rem;
  }

  .letters .press:last-child {
    margin-bottom: 2rem;
  }
</style>
