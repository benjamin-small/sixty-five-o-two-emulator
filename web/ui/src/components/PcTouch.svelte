<script lang="ts">
  import type { KeyName } from "emu6502-wasm-pc";
  import type { PcMachine } from "../lib/pc.svelte";
  import Pad from "./Pad.svelte";
  import TouchButton from "./TouchButton.svelte";

  let { machine }: { machine: PcMachine } = $props();

  const push = (key: KeyName) => machine.input.push(key, machine.ticks);
  const letGo = (key: KeyName) => machine.input.letGo(key, machine.ticks);

  /** Keeper's Light needs only the arrows, something to start with, and a way out. */
  const isOurs = $derived(machine.id === "keepers-light");
  const MENU: { name: string; key: KeyName }[] = [
    { name: "Esc", key: "escape" },
    { name: "Enter", key: "enter" },
    { name: "Alt", key: "alt" },
  ];
</script>

{#snippet button({ name, key }: (typeof MENU)[number], size?: "round" | "fire")}
  <TouchButton {name} {size} onpush={() => push(key)} onletgo={() => letGo(key)} />
{/snippet}

<!-- Touching these leaves the screen focused, so that its keys still work. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<div class="touch" role="group" aria-label="Keys" onmousedown={(event) => event.preventDefault()}>
  <Pad diagonals onpush={push} onletgo={letGo} />
  <div class="menu">
    {#each isOurs ? MENU.slice(0, 1) : MENU as it (it.key)}{@render button(it)}{/each}
  </div>
  <div class="round">
    {#if !isOurs}{@render button({ name: "Ctrl", key: "ctrl" }, "round")}{/if}
    {@render button(isOurs ? { name: "Start", key: "space" } : { name: "Space", key: "space" }, "round")}
  </div>
</div>

<style>
  .touch {
    display: none;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 0;
    padding: 0.875rem 0.5rem 0.25rem;
    user-select: none;
    -webkit-user-select: none;
    touch-action: none;
  }

  .menu,
  .round {
    display: flex;
    gap: 0.5rem;
  }

  .menu {
    align-self: end;
  }

  @media (any-pointer: coarse) {
    .touch {
      display: flex;
    }
  }

  @media (max-width: 32rem) {
    .menu {
      order: 1;
      flex: 1 0 100%;
      justify-content: center;
    }
  }

  /* A phone on its side: see Display.svelte, which is between them. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .touch {
      display: contents;
    }

    .round {
      flex-direction: column;
      grid-column: 3;
    }

    .menu {
      grid-row: 2;
      grid-column: 2;
      justify-content: center;
      padding-top: 0.5rem;
    }
  }
</style>
