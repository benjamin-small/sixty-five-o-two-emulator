<script lang="ts">
  import { tick } from "svelte";
  import type { FlagsState } from "emu6502-wasm";
  import { describeGoal, describeStop } from "../lib/breakpoints";
  import { describeWait } from "../lib/computers";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine, RegisterName } from "../lib/machine.svelte";
  import HexInput from "./HexInput.svelte";

  let { machine }: { machine: Machine } = $props();

  const FLAGS: { flag: keyof FlagsState; letter: string; meaning: string }[] = [
    { flag: "negative", letter: "N", meaning: "Negative: the last result had its top bit set" },
    { flag: "overflow", letter: "V", meaning: "Overflow: the last sum didn't fit as a signed number" },
    { flag: "decimal", letter: "D", meaning: "Decimal: sums work in decimal digits" },
    { flag: "interrupt_disable", letter: "I", meaning: "Interrupts off: requests to interrupt are ignored" },
    { flag: "zero", letter: "Z", meaning: "Zero: the last result was zero" },
    { flag: "carry", letter: "C", meaning: "Carry: the last sum carried over, or a shift pushed out a 1" },
  ];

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
  const registers: { id: RegisterName; name: string; value: string; meaning: string }[] = $derived([
    { id: "a", name: "A", value: hex2(cpu.a), meaning: "Accumulator: where arithmetic happens" },
    { id: "x", name: "X", value: hex2(cpu.x), meaning: "X: counts, and picks items from lists" },
    { id: "y", name: "Y", value: hex2(cpu.y), meaning: "Y: counts, and picks items from lists" },
    { id: "sp", name: "SP", value: hex2(cpu.sp), meaning: "Stack pointer: the next free place on the stack" },
    { id: "pc", name: "PC", value: hex4(cpu.pc), meaning: "Program counter: the address of the next program byte" },
  ]);
  const last = $derived(machine.look.last);
  /** Why it paused by itself, or what a long step is waiting for. */
  const why = $derived.by(() => {
    const { stop, goal } = machine;
    if (goal) return describeGoal(machine, goal);
    // There is a notice about locking up.
    return stop && stop.reason !== "jammed" ? describeStop(machine, stop) : "";
  });
</script>

<div class="fitted">
<section aria-label="Processor">
  <dl class="registers">
    {#each registers as { id, name, value, meaning } (id)}
      <div title={meaning}>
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
            <button bind:this={buttons[id]} aria-label="{name} is {value}. Change it" onclick={() => edit(id)}>{value}</button>
          {/if}
        </dd>
      </div>
    {/each}
  </dl>

  <ul class="flags" aria-label="Flags">
    {#each FLAGS as { flag, letter, meaning } (flag)}
      <li>
        <button
          class={{ on: cpu.flags[flag] }}
          title={meaning}
          aria-label={meaning.split(":")[0]}
          aria-pressed={cpu.flags[flag]}
          onclick={() => machine.flipFlag(flag)}
        >{letter}</button>
      </li>
    {/each}
  </ul>

  <p class="now">
    <span class="where">{machine.look.where}</span>
    <code>{machine.look.instruction}</code>
  </p>

  <p class="cycle" data-testid="cycle">
    <span class="why" role="status">{why}</span>
    {#if why}
      <!-- That says enough. -->
    {:else if !machine.readable}
      Pause or slow down to see what each clock cycle does. Click a value to change it.
    {:else if last}
      <span>Last cycle: {last.is_write ? "wrote" : "read"} <code>{hex2(last.value)}</code>
        {last.is_write ? "to" : "from"} <code>{hex4(last.address)}</code></span>
      <span>{last.stalled ? describeWait(machine.computer, last) : last.purpose}</span>
    {/if}
  </p>
</section>
</div>

<style>
  /* It fits itself to its box, which differs from view to view. */
  .fitted {
    container-type: inline-size;
  }

  section {
    display: grid;
    grid-template-columns: auto auto 1fr;
    align-items: center;
    gap: 0.375rem 1.75rem;
    padding: 0.75rem 1.125rem;
  }

  .registers {
    display: flex;
    gap: 1.125rem;
  }

  .registers div {
    display: flex;
    align-items: baseline;
    gap: 0.4rem;
  }

  dt {
    color: var(--muted);
    font-size: var(--small);
  }

  dd {
    font: 600 var(--large)/1.2 var(--mono);
  }

  /* Buttons that look like the values they hold, and take no more room. */
  dd button,
  li button {
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 6px;
    font: inherit;
    /* These change too often to fade. */
    transition: none;
  }

  dd button {
    margin: 0 -0.1875rem;
    padding: 0 0.1875rem;
    background: none;
  }

  dd button:hover {
    background: var(--sunken);
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  dd :global(.box) {
    margin: 0 -0.25rem;
  }

  dd :global(input) {
    font-size: 1.125rem;
    font-weight: 600;
  }

  .flags {
    display: flex;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li button {
    width: 1.625rem;
    background: var(--sunken);
    color: var(--muted);
    font: 600 var(--small)/1.625rem var(--mono);
  }

  li button:hover {
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  li button.on {
    background: var(--accent);
    color: var(--on-accent);
  }

  /* These change many times a second, so nothing may move when they do. */
  .now {
    display: flex;
    gap: 0.875rem;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .where {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  code {
    font-family: var(--mono);
  }

  .now code {
    flex: none;
    width: 11ch;
    margin-left: auto;
  }

  .cycle {
    display: flex;
    flex-wrap: wrap;
    grid-column: 1 / -1;
    gap: 0 1.25rem;
    min-height: 1.5em;
    color: var(--muted);
    font-size: var(--small);
  }

  .why {
    color: var(--text);
    font-weight: 600;
  }

  /* Still there, so that screen readers notice when it fills. */
  .why:empty {
    margin-right: -1.25rem;
  }

  .cycle code {
    color: var(--text);
  }

  @container (max-width: 50rem) {
    section {
      grid-template-columns: 1fr;
    }

    .registers {
      justify-content: space-between;
      gap: 0.5rem;
    }

    dd {
      font-size: 1.125rem;
    }

    .cycle {
      min-height: 3em;
      align-content: start;
    }
  }
</style>
