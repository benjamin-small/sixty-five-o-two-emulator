<script lang="ts">
  import { tick, untrack } from "svelte";
  import { hex2, hex4, parseHex } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowsIn } from "../lib/rows";
  import HexInput from "./HexInput.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 4;
  const LAST = 0xffff;
  /** Narrower than this, in pixels, sixteen bytes don't fit on a line. */
  const ROOM_FOR_16 = 470;
  /** Brighter than this counts as just used. */
  const LIT = 0.3;

  let grid: HTMLDivElement;
  let height = $state(0);
  let width = $state(ROOM_FOR_16);
  let editing: { address: number; value: string; draft?: string } | null = $state(null);
  let wanted = $state("");
  let lost = $state(false);

  const across = $derived(width < ROOM_FOR_16 ? 8 : 16);
  const down = $derived(rowsIn(height, FEWEST));
  $effect(() => {
    page.showing = across * down;
    // Bring the chosen byte back if there is no longer room for it.
    if (height > 0) untrack(() => page.goTo(page.selected));
  });

  const lines = $derived.by(() => {
    machine.steady;
    const { c64, heat } = machine;
    const first = Math.min(page.top, LAST + 1 - across * down);
    const bytes = c64.peekRange(first, across * down);
    return Array.from({ length: down }, (_, row) => {
      const start = first + row * across;
      return {
        start,
        bytes: Array.from({ length: across }, (_, column) => {
          const address = start + column;
          const use =
            heat.fetches[address] > LIT ? "ran" : heat.writes[address] > LIT ? "written" : heat.reads[address] > LIT ? "read" : "";
          return { address, value: hex2(bytes[address - first]), use };
        }),
      };
    });
  });

  const about = $derived.by(() => {
    const { names, c64 } = machine;
    const name = names.at(page.selected);
    const where = names.whereIs(page.selected, c64.regions());
    return name && name !== where ? `${name}, in ${where}` : where;
  });

  async function focusChosen() {
    await tick();
    grid.querySelector<HTMLElement>("[tabindex='0']")?.focus();
  }

  function move(address: number) {
    page.goTo(Math.min(Math.max(address, 0), LAST));
    void focusChosen();
  }

  function edit(address: number, draft?: string) {
    machine.pause();
    page.goTo(address);
    editing = { address, value: hex2(machine.c64.peek(address)), draft };
  }

  function keyDown(event: KeyboardEvent) {
    if (event.ctrlKey || event.metaKey || event.altKey || editing) return;
    const steps: Record<string, number> = {
      ArrowLeft: -1,
      ArrowRight: 1,
      ArrowUp: -across,
      ArrowDown: across,
      PageUp: -across * down,
      PageDown: across * down,
    };
    if (event.key in steps) move(page.selected + steps[event.key]);
    else if (/^[0-9a-f]$/i.test(event.key)) edit(page.selected, event.key.toUpperCase());
    else return;
    event.preventDefault();
  }

  function go() {
    const address = machine.names.find(wanted) ?? parseHex(wanted, 4);
    lost = address === null;
    if (address === null) return;
    page.goTo(address);
    wanted = "";
  }
</script>

<section class="panel" aria-label="Bytes">
  <div class="heading">
    <h2>Bytes</h2>
    <p class="about"><span class="mono">{hex4(page.selected)}</span> {about}</p>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        go();
      }}
    >
      <label for="address">Go to</label>
      <input
        id="address"
        list="names"
        bind:value={wanted}
        oninput={() => (lost = false)}
        onkeydown={(event) => {
          // Safari would spend the first Enter on closing the suggestions.
          if (event.key !== "Enter") return;
          event.preventDefault();
          go();
        }}
        aria-invalid={lost}
        aria-describedby={lost ? "lost" : undefined}
        placeholder="D020"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
      />
      <datalist id="names">
        {#each machine.names.all() as name (name)}<option value={name}></option>{/each}
      </datalist>
      <button>Go</button>
    </form>
  </div>
  {#if lost}
    <p class="lost" id="lost" role="alert">
      Type an address from 0 to FFFF{machine.program ? `, or one of ${machine.title}'s names such as lives` : ""}.
    </p>
  {/if}
  <div
    class="rows"
    style:--rows={FEWEST}
    bind:this={grid}
    bind:clientHeight={height}
    bind:clientWidth={width}
    role="grid"
    tabindex="-1"
    aria-label="Bytes of memory. Arrow keys move, Enter changes one."
    onkeydown={keyDown}
  >
    {#each lines as { start, bytes }, row (row)}
      <div class="line" role="row" style:--across={across}>
        <span class="address" role="rowheader">{hex4(start)}</span>
        {#each bytes as { address, value, use }, column (column)}
          {#if editing?.address === address}
            <span role="gridcell" class="editing">
              <HexInput
                label="New value for {hex4(address)}"
                digits={2}
                value={editing.value}
                draft={editing.draft}
                onset={(number) => machine.setByte(address, number)}
                onclose={(byKey) => {
                  editing = null;
                  if (byKey) void focusChosen();
                }}
              />
            </span>
          {:else}
            <button
              role="gridcell"
              class={[use, { chosen: address === page.selected }]}
              tabindex={address === page.selected ? 0 : -1}
              aria-label="{hex4(address)} is {value}"
              aria-selected={address === page.selected}
              data-address={hex4(address)}
              onclick={() => edit(address)}>{value}</button>
          {/if}
        {/each}
      </div>
    {/each}
  </div>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  .heading {
    flex-wrap: nowrap;
    align-items: center;
  }

  .about {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  form {
    display: flex;
    flex: none;
    align-items: center;
    gap: 0.5rem;
  }

  form input {
    width: 8rem;
    height: 1.875rem;
    padding: 0 0.5rem;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--surface);
    color: var(--text);
    font: var(--small) var(--mono);
  }

  form input::placeholder {
    color: var(--muted);
  }

  form button {
    min-height: 1.875rem;
    padding: 0 0.625rem;
    border-radius: 7px;
    font-size: var(--small);
  }

  .lost {
    margin-bottom: 0.375rem;
    font-size: var(--small);
  }

  @container (max-width: 24rem) {
    .heading {
      flex-wrap: wrap;
      row-gap: 0.25rem;
    }

    .about {
      flex-basis: 60%;
    }

    form {
      flex: 1;
    }

    form input {
      flex: 1;
      min-width: 0;
    }
  }

  .mono,
  .rows {
    font-family: var(--mono);
  }

  .line {
    display: grid;
    grid-template-columns: 5ch repeat(var(--across), minmax(0, 1fr));
    height: var(--row);
    line-height: var(--row);
  }

  .address {
    color: var(--muted);
  }

  .line button {
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    line-height: inherit;
    transition: none;
  }

  .line button:hover {
    background: var(--sunken);
  }

  .line .chosen {
    box-shadow: inset 0 0 0 1px var(--muted);
  }

  .line button:focus-visible {
    outline-offset: -2px;
  }

  .ran {
    color: var(--ran);
    font-weight: 600;
  }

  .read {
    color: var(--read);
    font-weight: 600;
  }

  .written {
    color: var(--written);
    font-weight: 600;
  }

  .editing {
    text-align: center;
  }
</style>
