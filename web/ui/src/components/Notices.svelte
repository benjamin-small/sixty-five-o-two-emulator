<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Machine } from "../lib/machine.svelte";
  import type { PcMachine } from "../lib/pc.svelte";

  let { machine, children }: { machine: Machine | PcMachine; /** What else to show there, under the rest. */ children?: Snippet } = $props();

  // A PC says why its program ended beside its files.
  const isJammed = $derived(machine.lockedUp && !("ending" in machine));

  /** Slower than this share of the wanted speed is worth mentioning. */
  const KEEPING_UP = 0.95;
</script>

<div class="notices">
  <div role="alert">
    {#if machine.problem}
      <div class="notice">
        <p>{machine.problem}</p>
        <button onclick={() => (machine.problem = "")}>Close</button>
      </div>
    {/if}
    {#if machine.sound.problem}
      <div class="notice">
        <p>{machine.sound.problem}</p>
        <button onclick={() => machine.sound.turnOff()}>Close</button>
      </div>
    {/if}
    {#if isJammed}
      <div class="notice">
        <p>The processor locked up. The program ran an instruction that stops it until it is reset.</p>
        <button onclick={() => machine.restart()}>Restart</button>
      </div>
    {/if}
  </div>
  <div role="status">
    {#if machine.running && machine.actualSpeed < KEEPING_UP}
      <div class="notice passing">
        <p>This computer is managing {Math.round(machine.actualSpeed * 100)}% of the chosen speed.</p>
      </div>
    {/if}
  </div>
  {@render children?.()}
</div>

<style>
  .notices {
    position: fixed;
    z-index: 1;
    inset: auto 1rem calc(var(--console) + 1rem);
    display: grid;
    justify-items: center;
    pointer-events: none;
  }

  .notice {
    display: flex;
    align-items: center;
    gap: 1rem;
    max-width: 38rem;
    margin-top: 0.5rem;
    padding: 0.625rem 0.625rem 0.625rem 1rem;
    border: 1px solid var(--accent);
    border-radius: var(--panel-radius);
    background: var(--surface);
    box-shadow: var(--shadow);
    pointer-events: auto;
  }

  /* It has nothing to press, and stays for as long as the computer is slow. */
  .passing {
    pointer-events: none;
  }

  p {
    overflow-wrap: anywhere;
  }

  button {
    flex: none;
    margin-left: auto;
  }
</style>
