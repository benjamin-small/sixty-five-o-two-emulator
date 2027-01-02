<script lang="ts">
  import { tick } from "svelte";
  import { isSame } from "../lib/breakpoints";
  import { pressOnName } from "../lib/code-keys";
  import { hex2, hex4, parseHex } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Variable } from "../lib/names";
  import type { Page } from "../lib/page.svelte";
  import HexInput from "./HexInput.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  /** How many of a variable's bytes to show. */
  const MOST = 4;
  /** Brighter than this counts as just written. */
  const LIT = 0.3;

  let list: HTMLUListElement;
  let box: HTMLInputElement;
  let wanted = $state("");
  /** The byte being changed, and in which row, as a byte can be in two. */
  let editing: string | null = $state(null);

  const named = $derived(machine.names.variables());
  // Once one of those has a name, it is among the rest.
  const added: Variable[] = $derived(
    page.watched.filter((address) => !named.some((it) => it.address === address)).map((address) => ({
      address,
      name: machine.names.at(address) || hex4(address),
      size: machine.names.sizeOf(address),
    })),
  );
  /** What the box asks for that isn't in the list yet, if it is anything. */
  const missing = $derived.by(() => {
    const address = machine.names.find(wanted) ?? parseHex(wanted, 4);
    const listed = [...added, ...named].some((it) => it.address === address);
    return address === null || listed ? null : address;
  });

  const shown = $derived.by(() => {
    const text = wanted.trim().toLowerCase();
    const isFound = ({ name, address }: Variable) =>
      name.toLowerCase().includes(text) || address === parseHex(text, 4);
    return [
      ...added.filter(isFound).map((it) => ({ ...it, own: true })),
      ...named.filter(isFound).map((it) => ({ ...it, own: false })),
    ];
  });

  const rows = $derived.by(() => {
    machine.steady;
    const { computer, heat, breakpoints } = machine;
    return shown.map(({ address, name, size, own }) => {
      const id = `${own ? "own" : "named"}-${address}-${name}`;
      const pause = breakpoints.find((it) => isSame(it, change(address, size)));
      const count = Math.min(size, MOST, 0x10000 - address);
      return {
        id,
        address,
        name,
        size,
        own,
        bytes: Array.from(computer.peekRange(address, count), (value, index) => ({
          id: `${id}-${index}`,
          address: address + index,
          value: hex2(value),
          written: heat.writes[address + index] > LIT,
        })),
        stop: pause ? (pause.enabled ? "on" : "off") : "",
      };
    });
  });

  const change = (address: number, size: number) =>
    ({ first: address, last: Math.min(address + size - 1, 0xffff), when: "changed" }) as const;

  function add() {
    if (missing === null) return;
    page.watched = [...page.watched, missing];
    wanted = "";
    box.focus();
  }

  function remove(address: number) {
    page.watched = page.watched.filter((it) => it !== address);
    box.focus();
  }

  function edit(id: string) {
    machine.pause();
    editing = id;
  }

  async function finish(id: string, byKey: boolean) {
    editing = null;
    await tick();
    if (byKey) list.querySelector<HTMLElement>(`[data-value="${id}"]`)?.focus();
  }
</script>

<section class="panel" aria-label="Variables">
  <form
    class="heading"
    onsubmit={(event) => {
      event.preventDefault();
      add();
    }}
  >
    <h2 data-explain="debugger/variables">Variables</h2>
    <input
      class="small"
      type="search"
      bind:this={box}
      bind:value={wanted}
      aria-label="Find a variable, or type an address to add"
      placeholder={named.length > 0 ? "Find" : "Address to add"}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    {#if missing !== null}
      <button class="small">Add {machine.names.at(missing) || hex4(missing)}</button>
    {/if}
  </form>
  <ul class="scrolls" bind:this={list}>
    {#each rows as { id, address, name, size, own, bytes, stop } (id)}
      <li>
        <button
          class={["name", { marked: page.isMarked(address) }]}
          data-explain="name"
          data-at={address}
          data-called={name}
          data-explain-row
          data-does="Click to show it in memory"
          onclick={() => {
            page.about = address;
            page.showByte(address);
          }}
          onkeydown={(event) => pressOnName(page, event, address)}
          onpointerenter={() => (page.pointed = address)}
          onpointerleave={() => (page.pointed = null)}>{name}</button>
        <span class="address">{hex4(address)}</span>
        <span class="values">
          {#each bytes as { id, address, value, written } (id)}
            {#if editing === id}
              <HexInput
                label="New value for {hex4(address)}"
                digits={2}
                {value}
                onset={(number) => machine.setByte(address, number)}
                onclose={(byKey) => finish(id, byKey)}
              />
            {:else}
              <button
                class={["value", { written }]}
                data-value={id}
                aria-label="{name}, {hex4(address)}, is {value}. Change it"
                onclick={() => edit(id)}>{value}</button>
            {/if}
          {/each}
          {#if size > bytes.length}<span class="address" data-explain="name" data-at={address} data-called={name} data-explain-row>…</span>{/if}
        </span>
        {#if own}
          <button class="icon" aria-label="Remove {name}" title="Remove" onclick={() => remove(address)}>
            <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
              <path d="M3 3 13 13M13 3 3 13" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
            </svg>
          </button>
        {/if}
        <button
          class="icon pause"
          aria-label="Pause when {name} changes"
          data-explain="debugger/watch"
          data-explain-row
          data-does={stop ? "Click to stop pausing for it" : "Click to pause when it changes"}
          aria-pressed={stop !== ""}
          onclick={() => machine.toggleBreakpoint(change(address, size))}
        ><span class={["dot", stop]}></span></button>
      </li>
    {:else}
      <li class="none">
        {#if missing !== null}
          Press Enter to add it.
        {:else if wanted.trim()}
          Nothing has that name. An address from 0 to FFFF can be added.
        {:else}
          This program came without names. Type an address to keep an eye on it here.
        {/if}
      </li>
    {/each}
  </ul>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  .heading {
    flex-wrap: nowrap;
    align-items: center;
    gap: 0.5rem;
  }

  .heading h2 {
    flex: 1;
  }

  input {
    flex: 0 1 9rem;
    width: 9rem;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 4.5ch 13ch auto auto;
    align-items: center;
    gap: 0 0.75rem;
    min-height: var(--row);
    font-family: var(--mono);
  }

  li button {
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    font: inherit;
  }

  .name {
    display: block;
    justify-self: start;
    max-width: 100%;
    overflow: hidden;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name:hover {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  .address {
    color: var(--muted);
  }

  .values {
    display: flex;
    gap: 1ch;
  }

  .value {
    font-weight: 600 !important;
  }

  .written {
    color: var(--written);
  }

  .icon {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: var(--row);
  }

  .pause {
    grid-column: 5;
  }

  .dot {
    width: 0.75rem;
    height: 0.75rem;
    border: 1.5px solid var(--dot);
    border-radius: 50%;
  }

  .pause:hover .dot,
  .off {
    border-color: var(--stop);
  }

  .on {
    border-color: var(--stop);
    background: var(--stop);
  }

  .none {
    display: block;
    color: var(--muted);
    font-family: var(--sans);
  }

  @container (max-width: 19rem) {
    li {
      grid-template-columns: minmax(0, 1fr) auto auto auto;
      gap: 0 0.5rem;
    }

    li > .address {
      display: none;
    }

    .values {
      gap: 0.5ch;
    }

    .pause {
      grid-column: 4;
    }
  }

  @media (any-pointer: coarse) {
    li {
      min-height: 2.25rem;
    }

    li button {
      min-height: 2.25rem;
    }

    .icon {
      width: 2.25rem;
    }
  }
</style>
