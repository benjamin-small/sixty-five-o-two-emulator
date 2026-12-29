<script lang="ts">
  import { describe } from "../lib/computers";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  /** The missing hardware people have already been told about. */
  let dismissed: string[] | null = $state.raw(null);

  /** Slower than this share of the wanted speed is worth mentioning. */
  const KEEPING_UP = 0.95;

  const list = new Intl.ListFormat("en");
  const missing = $derived(machine.missing.length > 0 && machine.missing !== dismissed);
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
    {#if machine.lockedUp}
      <div class="notice">
        <p>The processor locked up. The program ran an instruction that stops it until it is reset.</p>
        <button onclick={() => machine.restart()}>Restart</button>
      </div>
    {/if}
  </div>
  <div role="status">
    {#if missing}
      <div class="notice">
        <p>{machine.title} uses {list.format(machine.missing)}, which this {describe(machine.computer).name} doesn't have yet. It may look wrong or get stuck.</p>
        <button onclick={() => (dismissed = machine.missing)}>Close</button>
      </div>
    {/if}
    {#if machine.running && machine.actualSpeed < KEEPING_UP}
      <div class="notice">
        <p>This computer is managing {Math.round(machine.actualSpeed * 100)}% of the chosen speed.</p>
      </div>
    {/if}
  </div>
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

  p {
    overflow-wrap: anywhere;
  }

  button {
    flex: none;
    margin-left: auto;
  }
</style>
