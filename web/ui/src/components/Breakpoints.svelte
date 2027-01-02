<script lang="ts">
  import { tick } from "svelte";
  import type { When } from "../lib/breakpoints";
  import type { Page } from "../lib/page.svelte";
  import { Wrong, type BreakpointRow, type Shown } from "../lib/panels";

  let { machine, page }: { machine: Shown; page: Page } = $props();

  const id = $props.id();
  let list: HTMLUListElement;
  let placeBox: HTMLInputElement;
  let conditionBox: HTMLInputElement;
  let place = $state("");
  let when: When = $state("run");
  let condition = $state("");
  /** What is wrong with what someone typed, and in which box. */
  let wrong: { box: "place" | "condition"; why: string } | null = $state(null);

  const { whens, examples } = $derived(machine.panels);
  const rows = $derived.by(() => {
    machine.breakpoints;
    return machine.panels.breakpoints();
  });

  function add() {
    try {
      machine.panels.addBreakpoint(place, when, condition);
      place = condition = "";
      wrong = null;
      placeBox.focus();
    } catch (error) {
      const { message } = error as Error;
      const box = error instanceof Wrong ? error.box : "place";
      wrong = { box, why: message };
      (box === "place" ? placeBox : conditionBox).focus();
    }
  }

  async function remove(index: number) {
    machine.panels.removeBreakpoint(index);
    await tick();
    // Leave the keyboard somewhere useful.
    const left = list.querySelectorAll<HTMLElement>(".remove");
    (left[Math.min(index, left.length - 1)] ?? placeBox).focus();
  }

  /** Show what it is about: its line of code, or its byte of memory. */
  function show({ address, bank, isCode }: NonNullable<BreakpointRow["place"]>) {
    if (isCode) page.goToCode(address, bank);
    else page.showByte(address);
  }

  // Safari would spend the first Enter on closing the suggestions.
  function enter(event: KeyboardEvent) {
    if (event.key !== "Enter") return;
    event.preventDefault();
    add();
  }
</script>

<section class="panel" aria-label="Breakpoints">
  <div class="heading"><h2 data-explain="debugger/breakpoint">Breakpoints</h2></div>
  <ul bind:this={list}>
    {#each rows as { name, when, enabled, hits, place }, index (index)}
      <li class={{ off: !enabled }}>
        <input
          type="checkbox"
          checked={enabled}
          aria-label="Pause for {name}"
          onchange={(event) => machine.panels.turnBreakpoint(index, event.currentTarget.checked)}
        />
        {#if place}
          <button class="name" data-explain="name" data-at={place.address} data-bank={place.bank} data-called={name} data-explain-row data-does="Click to show it" onclick={() => show(place)}>{name}</button>
        {:else}<span class="name">{name}</span>{/if}
        <span class="when" data-explain={!place || place.isCode ? "debugger/breakpoint" : "debugger/watch"} data-explain-row>{when}</span>
        <span class="times">{hits} {hits === 1 ? "time" : "times"}</span>
        <button class="remove" aria-label="Remove {name}" title="Remove" onclick={() => remove(index)}>
          <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
            <path d="M3 3 13 13M13 3 3 13" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
          </svg>
        </button>
      </li>
    {:else}
      <li class="none">Nothing will pause it. Click beside a line of code, or add a reason here.</li>
    {/each}
  </ul>
  <form
    onsubmit={(event) => {
      event.preventDefault();
      add();
    }}
  >
    <input
      class="small"
      bind:this={placeBox}
      bind:value={place}
      list="{id}-names"
      aria-label="{examples.place} to pause for"
      placeholder={examples.place}
      aria-invalid={wrong?.box === "place"}
      aria-describedby={wrong?.box === "place" ? `${id}-wrong` : undefined}
      oninput={() => (wrong = null)}
      onkeydown={enter}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    <datalist id="{id}-names">
      {#each machine.names.all() as name (name)}<option value={name}></option>{/each}
    </datalist>
    <span data-explain="debugger/watch"><select class="small" bind:value={when} aria-label="When to pause">
      {#each Object.entries(whens) as [value, words] (value)}
        <option {value}>{words[0].toUpperCase()}{words.slice(1)}</option>
      {/each}
    </select></span>
    <input
      class="small"
      data-explain="debugger/condition"
      bind:this={conditionBox}
      bind:value={condition}
      aria-label="Only if, for example {examples.condition}"
      placeholder="Only if, e.g. {examples.condition}"
      aria-invalid={wrong?.box === "condition"}
      aria-describedby={wrong?.box === "condition" ? `${id}-wrong` : undefined}
      oninput={() => (wrong = null)}
      onkeydown={enter}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    <button class="small">Add</button>
    {#if wrong}<p class="wrong" id="{id}-wrong" role="alert">{wrong.why}</p>{/if}
  </form>
</section>

<style>
  .panel {
    container-type: inline-size;
    font-size: var(--small);
  }

  .heading {
    margin-bottom: 0;
  }

  ul {
    flex: 1 1 auto;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  /* Where the page fills the window, the list scrolls instead. */
  :global(.wide) ul {
    flex-basis: 0;
    min-height: 3rem;
  }

  li {
    display: grid;
    grid-template-columns: auto minmax(0, auto) minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 0 0.75rem;
    min-height: 2rem;
  }

  li + li {
    border-top: 1px solid var(--line);
  }

  li input {
    width: 1rem;
    height: 1rem;
    margin: 0;
    accent-color: var(--stop);
  }

  .name,
  .remove {
    min-height: 0;
    border: 0;
    background: none;
    font-size: inherit;
  }

  .name {
    justify-content: start;
    overflow: hidden;
    padding: 0;
    font-family: var(--mono);
    font-weight: 600;
    text-overflow: ellipsis;
  }

  .name:hover {
    background: none;
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  .when,
  .times,
  .none {
    color: var(--muted);
  }

  .times {
    font-variant-numeric: tabular-nums;
  }

  .remove {
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    color: var(--muted);
  }

  .off .name,
  .off .when {
    text-decoration: line-through;
    text-decoration-color: var(--muted);
  }

  .off .name {
    color: var(--muted);
  }

  .none {
    display: block;
    padding-top: 0.375rem;
  }

  form {
    display: grid;
    flex: none;
    grid-template-columns: 1fr auto 1fr auto;
    gap: 0.375rem;
    padding-top: 0.5rem;
  }

  /* As large as its place, as the others are. */
  form > span {
    display: grid;
  }

  .wrong {
    grid-column: 1 / -1;
  }

  @container (max-width: 36rem) {
    li {
      grid-template-columns: auto minmax(0, 1fr) auto auto;
      padding: 0.25rem 0;
    }

    .name {
      grid-row: 1;
      grid-column: 2;
    }

    .when {
      grid-row: 2;
      grid-column: 2;
    }

    li input,
    .times,
    .remove {
      grid-row: 1 / 3;
    }

    form {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
