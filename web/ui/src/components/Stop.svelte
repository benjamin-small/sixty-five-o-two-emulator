<script lang="ts">
  import type { Stops } from "../lib/breakpoints";

  // The space beside a line of code or of its source, with a dot where there is a breakpoint.
  // The list that it is in does what a click asks for.
  let { stop }: { stop: Stops } = $props();
</script>

<span class="gutter" data-explain="debugger/breakpoint" data-does={stop ? "Click to stop pausing here" : "Click to pause here"}>
  <span class={["dot", stop]}></span>
  {#if stop}<span class="unseen">Breakpoint{stop === "off" ? ", off" : ""}</span>{/if}
</span>

<style>
  .gutter {
    display: grid;
    place-items: center;
    margin-right: -0.5rem;
    cursor: pointer;
  }

  .dot {
    width: 0.75rem;
    height: 0.75rem;
    border: 2px solid var(--stop);
    border-radius: 50%;
    opacity: 0;
  }

  .always,
  .sometimes,
  .off {
    opacity: 1;
  }

  .always {
    background: var(--stop);
  }

  .sometimes {
    border-width: 4px;
  }

  .gutter:hover .dot:not(.always, .sometimes, .off) {
    opacity: 0.5;
  }
</style>
