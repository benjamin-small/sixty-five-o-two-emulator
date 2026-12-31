<script lang="ts">
  import { tick } from "svelte";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine, RegisterName } from "../lib/machine.svelte";
  import HexInput from "./HexInput.svelte";

  interface Props {
    machine: Machine;
    /** One under the other, with something about each. */
    noted?: boolean;
  }

  let { machine, noted = false }: Props = $props();

  let editing: RegisterName | null = $state(null);
  const buttons: Partial<Record<RegisterName, HTMLButtonElement>> = $state({});

  function edit(id: RegisterName) {
    machine.pause();
    editing = id;
  }

  async function finish(id: RegisterName, byKey: boolean) {
    editing = null;
    await tick();
    if (byKey) buttons[id]?.focus();
  }

  const cpu = $derived(machine.look.cpu);
  const before = $derived(machine.look.before);
  const registers: { id: RegisterName; name: string; value: string; meaning: string; note: string }[] = $derived([
    { id: "a", name: "A", value: hex2(cpu.a), meaning: "Accumulator: where arithmetic happens", note: `${cpu.a}` },
    { id: "x", name: "X", value: hex2(cpu.x), meaning: "X: counts, and picks items from lists", note: `${cpu.x}` },
    { id: "y", name: "Y", value: hex2(cpu.y), meaning: "Y: counts, and picks items from lists", note: `${cpu.y}` },
    { id: "sp", name: "SP", value: hex2(cpu.sp), meaning: "Stack pointer: the next free place on the stack", note: `next free at 01${hex2(cpu.sp)}` },
    { id: "pc", name: "PC", value: hex4(cpu.pc), meaning: "Program counter: the address of the next program byte", note: noted ? machine.names.offset(cpu.pc) : "" },
  ]);
  const changed = (id: RegisterName) => before !== null && before[id] !== cpu[id];
</script>

<dl class={{ noted }}>
  {#each registers as { id, name, value, meaning, note } (id)}
    <div title={id === "sp" ? undefined : meaning} data-explain={id === "sp" ? "register/sp" : undefined} data-explain-row={noted || undefined} data-does="Click to change it">
      <dt>{name}</dt>
      <dd data-register={name}>
        {#if editing === id}
          <HexInput
            label="New value for {name}"
            digits={value.length}
            {value}
            onset={(number) => machine.setRegister(id, number)}
            onclose={(byKey) => finish(id, byKey)}
          />
        {:else}
          <button class={{ changed: changed(id) }} bind:this={buttons[id]} aria-label="{name} is {value}. Change it" onclick={() => edit(id)}>{value}</button>
        {/if}
      </dd>
      {#if noted}<span class="note">{note}</span>{/if}
    </div>
  {/each}
</dl>

<style>
  dl {
    display: flex;
    gap: 1.125rem;
  }

  div {
    display: flex;
    align-items: baseline;
    gap: 0.4rem;
  }

  dt {
    color: var(--muted);
    font-size: var(--small);
  }

  dd {
    font: 600 var(--register, var(--large))/1.2 var(--mono);
  }

  /* Buttons that look like the values they hold, and take no more room. */
  button {
    min-height: 0;
    margin: 0 -0.1875rem;
    padding: 0 0.1875rem;
    border: 0;
    border-radius: 6px;
    background: none;
    font: inherit;
    /* These change too often to fade. */
    transition: none;
  }

  button:hover {
    background: var(--sunken);
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  .changed {
    color: var(--written);
  }

  dd :global(.box) {
    margin: 0 -0.25rem;
  }

  dd :global(input) {
    font-size: 1.125rem;
    font-weight: 600;
  }

  .noted {
    display: block;
  }

  .noted div {
    display: grid;
    grid-template-columns: 1.75rem 3.25rem minmax(0, 1fr);
    height: var(--row);
    line-height: var(--row);
  }

  .noted dd {
    --register: 0.9375rem;
    line-height: inherit;
  }

  .noted dd :global(input) {
    height: 1.125rem;
    font-size: 0.875rem;
  }

  .note {
    overflow: hidden;
    color: var(--muted);
    font: var(--small) / var(--row) var(--mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
