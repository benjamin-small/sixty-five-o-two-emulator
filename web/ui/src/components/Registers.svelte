<script lang="ts">
  import type { Machine } from "../lib/machine.svelte";
  import Flags from "./Flags.svelte";
  import RegisterList from "./RegisterList.svelte";

  let { machine }: { machine: Machine } = $props();

  /** Narrower than this, in pixels, they are a list, with room for a note about each. */
  const ROOM_FOR_ROW = 470;
  let width = $state(ROOM_FOR_ROW);
  const noted = $derived(width < ROOM_FOR_ROW);
</script>

<section class={["panel", { noted }]} aria-label="Registers" bind:clientWidth={width}>
  {#if noted}<div class="heading"><h2>Registers</h2></div>{/if}
  <div class="values">
    <RegisterList {machine} {noted} />
    <Flags {machine} numbered />
  </div>
</section>

<style>
  .panel {
    flex: none;
  }

  .values {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1.25rem;
  }

  /* Its button for arranging has the corner. */
  .panel:not(.noted) .values {
    padding-right: var(--corner, 0px);
  }

  .values > :global(dl) {
    --register: 1rem;
    gap: 0.875rem;
  }

  .noted .values {
    display: grid;
    gap: 0.375rem;
    justify-content: stretch;
  }
</style>
