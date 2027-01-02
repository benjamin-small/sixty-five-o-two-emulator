<script lang="ts">
  import { tick } from "svelte";
  import type { Shown } from "../lib/panels";
  import HexInput from "./HexInput.svelte";

  interface Props {
    machine: Shown;
    /** One under the other, with something about each. */
    noted?: boolean;
  }

  let { machine, noted = false }: Props = $props();

  let editing: string | null = $state(null);
  const buttons: Record<string, HTMLButtonElement> = $state({});

  function edit(id: string) {
    machine.pause();
    editing = id;
  }

  async function finish(id: string, byKey: boolean) {
    editing = null;
    await tick();
    if (byKey) buttons[id]?.focus();
  }

  const registers = $derived.by(() => {
    machine.look;
    return machine.panels.registers().map((it) => ({ ...it, value: it.value.toString(16).toUpperCase().padStart(it.digits, "0") }));
  });
  /** Whether there are too many for a row. */
  const many = $derived(registers.length > 8);
  /** Those of a size line up. */
  const groups = $derived(many ? [registers.filter(({ digits }) => digits > 4), registers.filter(({ digits }) => digits <= 4)] : [registers]);
</script>

{#each groups as group, index (index)}
  <dl class={{ noted: noted && !many, many }}>
    {#each group as { id, name, value, digits, quiet, note, changed } (id)}
      <div data-explain="register/{id}" data-explain-row={noted || undefined} data-does="Click to change it" class={{ wide: digits > 4 }}>
        <dt>{name}</dt>
        <dd data-register={name}>
          {#if editing === id}
            <HexInput
              label="New value for {name}"
              digits={value.length}
              {value}
              onset={(number) => machine.panels.setRegister(id, number)}
              onclose={(byKey) => finish(id, byKey)}
            />
          {:else}
            <button class={{ changed }} bind:this={buttons[id]} aria-label="{name} is {value}. Change it" onclick={() => edit(id)}>{#if quiet > 0}<span class="quiet">{value.slice(0, quiet)}</span>{/if}{value.slice(quiet)}</button>
          {/if}
        </dd>
        {#if noted && !many}<span class="note">{note}</span>{/if}
      </div>
    {/each}
  </dl>
{/each}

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

  .many {
    flex-wrap: wrap;
    align-content: start;
    gap: 0.1875rem 0.75rem;
  }

  .many div {
    width: 4.5rem;
    gap: 0.25rem;
  }

  .many .wide {
    width: 7.75rem;
  }

  .many dt {
    width: 2rem;
  }

  .many dd {
    --register: 0.9375rem;
  }

  .many dd :global(input) {
    height: 1.25rem;
    font-size: 0.875rem;
  }

  /* A 16-bit program only uses the other half. */
  .quiet {
    color: var(--muted);
    font-weight: 400;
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
