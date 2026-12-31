<script lang="ts">
  import { FLAG_LETTERS } from "../lib/ahead";
  import type { Machine } from "../lib/machine.svelte";

  interface Props {
    machine: Machine;
    /** Say 0 or 1 beside each. */
    numbered?: boolean;
  }

  let { machine, numbered = false }: Props = $props();

  /** What a screen reader calls them. */
  const NAMES: Record<string, string> = {
    N: "Negative", V: "Overflow", D: "Decimal", I: "Interrupts off", Z: "Zero", C: "Carry",
  };

  const { flags } = $derived(machine.look.cpu);
  const before = $derived(machine.look.before);
</script>

<ul class={{ numbered }} aria-label="Flags">
  {#each FLAG_LETTERS as [letter, flag] (flag)}
    <li>
      <button
        class={{ on: flags[flag], changed: before !== null && before.flags[flag] !== flags[flag] }}
        data-explain="flag/{letter.toLowerCase()}"
        data-does="Click to switch it"
        aria-label={NAMES[letter]}
        aria-pressed={flags[flag]}
        onclick={() => machine.flipFlag(flag)}
      >{letter}{#if numbered}<span>{Number(flags[flag])}</span>{/if}</button>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    width: 1.625rem;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: var(--sunken);
    color: var(--muted);
    font: 600 var(--small)/1.625rem var(--mono);
    /* These change too often to fade. */
    transition: none;
  }

  button:hover {
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  .on {
    background: var(--accent);
    color: var(--on-accent);
  }

  .numbered li {
    flex: 1;
  }

  .numbered button {
    gap: 0.3em;
    width: 100%;
    min-width: 1.875rem;
    line-height: 1.375rem;
  }

  .numbered span {
    font-weight: 400;
  }

  .numbered .changed {
    box-shadow: inset 0 -3px 0 var(--written);
  }

  .numbered .on.changed {
    box-shadow: inset 0 -3px 0 var(--on-accent);
  }

  @media (any-pointer: coarse) {
    .numbered button {
      line-height: 2rem;
    }
  }
</style>
