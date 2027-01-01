<script lang="ts" module>
  export type Direction = "up" | "down" | "left" | "right";
</script>

<script lang="ts">
  interface Props {
    /** Between two directions, push both. */
    diagonals: boolean;
    onpush: (way: Direction) => void;
    onletgo: (way: Direction) => void;
  }

  let { diagonals, onpush, onletgo }: Props = $props();

  let pad: HTMLDivElement;
  let pushed: Direction[] = $state.raw([]);
  /** The tangent of 22.5 degrees, so that all eight directions are as wide. */
  const DIAGONAL = 0.414;

  function pushOnly(ways: Direction[]) {
    for (const way of pushed) if (!ways.includes(way)) onletgo(way);
    for (const way of ways) if (!pushed.includes(way)) onpush(way);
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
    if (diagonals && near > far * DIAGONAL) return [across, along];
    return [Math.abs(x) > Math.abs(y) ? across : along];
  }

  function byKey(way: Direction, down: boolean) {
    return (event: KeyboardEvent) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      if (event.repeat) return;
      if (down) onpush(way);
      else onletgo(way);
    };
  }

  const WAYS: { way: Direction; name: string; turn: number }[] = [
    { way: "up", name: "Up", turn: 0 },
    { way: "left", name: "Left", turn: 270 },
    { way: "right", name: "Right", turn: 90 },
    { way: "down", name: "Down", turn: 180 },
  ];
</script>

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
    <!-- Screen readers press a button by sending only a click. -->
    <button
      class={[way, { pushed: pushed.includes(way) }]}
      aria-label={name}
      onclick={() => {
        onpush(way);
        onletgo(way);
      }}
      onkeydown={byKey(way, true)}
      onkeyup={byKey(way, false)}
    >
      <svg viewBox="0 0 24 24" width="28" height="28" aria-hidden="true" style:rotate="{turn}deg">
        <path d="m6 14 6-6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>
  {/each}
</div>

<style>
  .pad {
    display: grid;
    grid-template:
      ". up ." 3.25rem
      "left . right" 3.25rem
      ". down ." 3.25rem / 3.25rem 3.25rem 3.25rem;
    touch-action: none;
  }

  button {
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

  .pushed {
    background: var(--accent);
    color: var(--on-accent);
  }

  /* A phone on its side: see Display.svelte, which is between the controls. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .pad {
      grid-column: 1;
    }
  }
</style>
