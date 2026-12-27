<script lang="ts">
  import type { FlagsState } from "emu6502-wasm";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  /** Slower than this, single cycles can be read as they go by. */
  const READABLE = 10;

  const FLAGS: { flag: keyof FlagsState; letter: string; meaning: string }[] = [
    { flag: "negative", letter: "N", meaning: "Negative: the last result had its top bit set" },
    { flag: "overflow", letter: "V", meaning: "Overflow: the last sum didn't fit as a signed number" },
    { flag: "decimal", letter: "D", meaning: "Decimal: sums work in decimal digits" },
    { flag: "interrupt_disable", letter: "I", meaning: "Interrupts off: requests to interrupt are ignored" },
    { flag: "zero", letter: "Z", meaning: "Zero: the last result was zero" },
    { flag: "carry", letter: "C", meaning: "Carry: the last sum carried over, or a shift pushed out a 1" },
  ];

  const cpu = $derived(machine.look.cpu);
  const registers = $derived([
    { name: "A", value: hex2(cpu.a), meaning: "Accumulator: where arithmetic happens" },
    { name: "X", value: hex2(cpu.x), meaning: "X: counts, and picks items from lists" },
    { name: "Y", value: hex2(cpu.y), meaning: "Y: counts, and picks items from lists" },
    { name: "SP", value: hex2(cpu.sp), meaning: "Stack pointer: the next free place on the stack" },
    { name: "PC", value: hex4(cpu.pc), meaning: "Program counter: the address of the next program byte" },
  ]);
  const readable = $derived(!machine.running || machine.speed <= READABLE);
  const last = $derived(machine.look.last);
</script>

<section aria-label="Processor">
  <dl class="registers">
    {#each registers as { name, value, meaning } (name)}
      <div title={meaning}>
        <dt>{name}</dt>
        <dd data-register={name}>{value}</dd>
      </div>
    {/each}
  </dl>

  <ul class="flags" aria-label="Flags">
    {#each FLAGS as { flag, letter, meaning } (flag)}
      <li class={{ on: cpu.flags[flag] }} title={meaning}>
        {letter}<span class="unseen">{cpu.flags[flag] ? " on" : " off"}</span>
      </li>
    {/each}
  </ul>

  <p class="now">
    <span class="where">{machine.look.where}</span>
    <code>{machine.look.instruction}</code>
  </p>

  <p class="cycle" data-testid="cycle">
    {#if !readable}
      Pause or slow down to see what each clock cycle does.
    {:else if last}
      <span>Last cycle: {last.is_write ? "wrote" : "read"} <code>{hex2(last.value)}</code>
        {last.is_write ? "to" : "from"} <code>{hex4(last.address)}</code></span>
      <span>{last.stalled ? "waiting for the video chip" : last.purpose}</span>
    {/if}
  </p>
</section>

<style>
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

  .flags {
    display: flex;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    width: 1.625rem;
    border-radius: 6px;
    background: var(--sunken);
    color: var(--muted);
    font: 600 var(--small)/1.625rem var(--mono);
    text-align: center;
  }

  li.on {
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

  .cycle code {
    color: var(--text);
  }

  @media (max-width: 50rem) {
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
