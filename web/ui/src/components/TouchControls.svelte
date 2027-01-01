<script lang="ts">
  import type { Button, Way } from "../lib/input";
  import type { Machine } from "../lib/machine.svelte";
  import Pad from "./Pad.svelte";
  import TouchButton from "./TouchButton.svelte";

  let { machine }: { machine: Machine } = $props();

  /** Whether these are an NES controller's buttons, and not a joystick's. */
  const isController = $derived(machine.mode === "controller");

  const cycles = () => machine.computer.cpu.cycles;

  function push(what: Way | Button) {
    if (isController) machine.input.pushButton(what as Button, cycles());
    else machine.input.push(what as Way, cycles());
  }

  function letGo(what: Way | Button) {
    if (isController) machine.input.letGoButton(what as Button, cycles());
    else machine.input.letGo(what as Way, cycles());
  }
</script>

{#snippet button(what: Way | Button, name: string, size?: "round" | "fire")}
  <TouchButton {name} {size} onpush={() => push(what)} onletgo={() => letGo(what)} />
{/snippet}

<!-- Touching these leaves the screen focused, so that its keys still work. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<div class="touch" role="group" aria-label={isController ? "Controller" : "Joystick"} onmousedown={(event) => event.preventDefault()}>
  <!-- Between two directions, a controller sends both. -->
  <Pad diagonals={isController} onpush={push} onletgo={letGo} />
  {#if isController}
    <div class="menu">{@render button("select", "Select")}{@render button("start", "Start")}</div>
    <div class="letters">{@render button("b", "B", "round")}{@render button("a", "A", "round")}</div>
  {:else}
    <div class="fire">{@render button("fire", "Fire", "fire")}</div>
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

  /* A phone on its side: see Display.svelte, which places these. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .touch {
      display: contents;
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

  .menu,
  .letters {
    display: flex;
    gap: 0.5rem;
  }

  .menu {
    align-self: end;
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
  .letters > :global(:first-child) {
    margin-top: 2rem;
  }

  .letters > :global(:last-child) {
    margin-bottom: 2rem;
  }
</style>
