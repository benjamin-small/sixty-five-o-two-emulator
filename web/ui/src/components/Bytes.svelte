<script lang="ts">
  import { tick, untrack } from "svelte";
  import { pressOnName } from "../lib/code-keys";
  import { hex2 } from "../lib/hex";
  import type { Page } from "../lib/page.svelte";
  import type { Shown } from "../lib/panels";
  import { rowsIn } from "../lib/rows";
  import GoTo from "./GoTo.svelte";
  import HexInput from "./HexInput.svelte";

  let { machine, page }: { machine: Shown; page: Page } = $props();

  const FEWEST = 4;
  const { size, width: letters, write } = $derived(machine.panels.addresses);
  const last = $derived(size - 1);
  /** Narrower than this, in pixels, sixteen bytes don't fit on a line. */
  const ROOM_FOR_16 = 440;
  /** The same for what they are as characters. */
  const ROOM_FOR_TEXT = 560;

  let grid: HTMLDivElement;
  let height = $state(0);
  let width = $state(ROOM_FOR_16);
  let editing: { address: number; value: string; draft?: string } | null = $state(null);

  const across = $derived(width < ROOM_FOR_16 ? 8 : 16);
  const spelled = $derived(width >= ROOM_FOR_TEXT);
  const down = $derived(rowsIn(height, FEWEST));
  $effect(() => {
    page.showing = across * down;
    // Bring the chosen byte back if there is no longer room for it.
    if (height > 0) untrack(() => page.goTo(page.selected));
  });

  const lines = $derived.by(() => {
    machine.steady;
    const { computer, panels } = machine;
    const first = Math.min(page.top, size - across * down);
    const bytes = computer.peekRange(first, across * down);
    return Array.from({ length: down }, (_, row) => {
      const start = first + row * across;
      return {
        start,
        text: Array.from(bytes.subarray(start - first, start - first + across), (byte) => panels.characterOf(byte)).join(""),
        bytes: Array.from({ length: across }, (_, column) => {
          const address = start + column;
          return { address, value: hex2(bytes[address - first]), use: panels.useOf(address) };
        }),
      };
    });
  });

  const about = $derived.by(() => {
    machine.steady;
    return machine.panels.describeByte(page.selected);
  });

  async function focusChosen() {
    await tick();
    grid.querySelector<HTMLElement>("[tabindex='0']")?.focus();
  }

  function move(address: number) {
    page.goTo(Math.min(Math.max(address, 0), last));
    void focusChosen();
  }

  function edit(address: number, draft?: string) {
    machine.pause();
    page.goTo(address);
    editing = { address, value: hex2(machine.computer.peek(address)), draft };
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
    else {
      // Names, and what uses what, are only for the other computers so far.
      if (machine.kind !== "pc") pressOnName(page, event, page.selected);
      return;
    }
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Bytes">
  <div class="heading">
    <h2 data-explain="debugger/bytes">Memory</h2>
    <p class="about" data-explain="byte" data-at={page.selected}><span class="mono">{write(page.selected)}</span> {about}</p>
    {#if machine.kind !== "pc"}
      <button class="small" aria-label="Name {write(page.selected)}, or write about it" data-explain="debugger/notes" data-does="Click to name the chosen byte, or write about it"
        aria-haspopup="dialog" onclick={() => page.note(page.selected, "name")}>
        <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 13l.7-3L10.8 2.9l2.3 2.3L6 12.3zM9.3 4.4l2.3 2.3" /></svg>
      </button>
    {/if}
    <GoTo {machine} label="Go to a byte, by {machine.kind === 'pc' ? '' : 'name or '}address" onplace={(address, bank) => page.goTo(address, bank)} />
  </div>
  <div
    class="rows"
    style:--rows={FEWEST}
    bind:this={grid}
    bind:clientHeight={height}
    bind:clientWidth={width}
    role="grid"
    tabindex="-1"
    style:--address="{letters + 1}ch"
    aria-label="Bytes of memory. Arrow keys move, Enter changes one."
    onkeydown={keyDown}
  >
    {#each lines as { start, bytes, text }, row (row)}
      <div class={["line", { spelled }]} role="row" style:--across={across}>
        <span class="address" role="rowheader">{write(start)}</span>
        {#each bytes as { address, value, use }, column (column)}
          {#if editing?.address === address}
            <span role="gridcell" class="editing">
              <HexInput
                label="New value for {write(address)}"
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
              class={[use, { chosen: address === page.selected, marked: page.isMarked(address) }]}
              tabindex={address === page.selected ? 0 : -1}
              aria-label="{write(address)} is {value}"
              aria-selected={address === page.selected}
              data-address={write(address)}
              data-explain="byte"
              data-at={address}
              data-does="Click to change it"
              onclick={() => edit(address)}>{value}</button>
          {/if}
        {/each}
        {#if spelled}<span class="text" role="gridcell" aria-label="As characters: {text}">{text}</span>{/if}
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
    flex: 1 0.3 10rem;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mono,
  .rows {
    font-family: var(--mono);
  }

  .line {
    display: grid;
    grid-template-columns: var(--address) repeat(var(--across), minmax(0, 1fr));
    height: var(--row);
    line-height: var(--row);
  }

  .spelled {
    grid-template-columns: var(--address) repeat(var(--across), minmax(0, 1fr)) calc(var(--across) * 1ch + 1.5ch);
  }

  .address,
  .text {
    color: var(--muted);
  }

  .text {
    padding-left: 1.5ch;
    white-space: pre;
  }

  /* Halves are easier to count along. */
  .line > :nth-child(10) {
    margin-left: 0.25ch;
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

  .heading path {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
