<script lang="ts">
  import type { Shown } from "../lib/panels";
  import Flags from "./Flags.svelte";
  import RegisterList from "./RegisterList.svelte";

  let { machine }: { machine: Shown } = $props();

  /** Narrower than this, in pixels, they are a list, with room for a note about each. */
  const ROOM_FOR_ROW = 470;
  let width = $state(ROOM_FOR_ROW);
  const noted = $derived(width < ROOM_FOR_ROW);
  /** In a row, but with no space to spare. */
  const ROOM_TO_SPARE = 540;
</script>

<section class={["panel", { noted, many: machine.panels.addresses.width > 4, close: width < ROOM_TO_SPARE }]} aria-label="Registers" bind:clientWidth={width}>
  {#if noted}<div class="heading"><h2 data-explain="debugger/registers">Registers</h2></div>{/if}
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

  .close:not(.noted) .values {
    column-gap: 0.75rem;
  }

  .close:not(.noted) .values > :global(dl) {
    gap: 0.5rem;
  }

  /* Too many for one row */
  .many .values {
    display: grid;
    gap: 0.5rem;
  }

  .panel.many .values > :global(dl) {
    gap: 0.1875rem 0.75rem;
  }

  .many .values > :global(ul) {
    max-width: 26rem;
  }

  .noted .values {
    display: grid;
    gap: 0.375rem;
    justify-content: stretch;
  }
</style>
