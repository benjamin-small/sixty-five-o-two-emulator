<script lang="ts">
  import { tick, untrack } from "svelte";
  import { pressOnName } from "../lib/code-keys";
  import { hex2, hex4 } from "../lib/hex";
  import { characterOf } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowsIn } from "../lib/rows";
  import GoTo from "./GoTo.svelte";
  import HexInput from "./HexInput.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 4;
  const LAST = 0xffff;
  /** Narrower than this, in pixels, sixteen bytes don't fit on a line. */
  const ROOM_FOR_16 = 440;
  /** The same for what they are as characters. */
  const ROOM_FOR_TEXT = 560;
  /** Brighter than this counts as just used. */
  const LIT = 0.3;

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
    const { computer, heat } = machine;
    const first = Math.min(page.top, LAST + 1 - across * down);
    const bytes = computer.peekRange(first, across * down);
    return Array.from({ length: down }, (_, row) => {
      const start = first + row * across;
      return {
        start,
        text: Array.from(bytes.subarray(start - first, start - first + across), characterOf(computer)).join(""),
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
    const { names, computer } = machine;
    const name = names.at(page.selected);
    machine.steady;
    const where = names.whereIs(page.selected, computer.regions());
    const comment = names.comment(page.selected);
    return `${name && name !== where ? `${name}, in ${where}` : where}${comment ? ` ; ${comment}` : ""}`;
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
    else return pressOnName(page, event, page.selected);
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Bytes">
  <div class="heading">
    <h2 data-explain="debugger/bytes">Memory</h2>
    <p class="about" data-explain="byte" data-at={page.selected}><span class="mono">{hex4(page.selected)}</span> {about}</p>
    <button class="small" aria-label="Name {hex4(page.selected)}, or write about it" data-explain="debugger/notes" data-does="Click to name the chosen byte, or write about it"
      aria-haspopup="dialog" onclick={() => page.note(page.selected, "name")}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 13l.7-3L10.8 2.9l2.3 2.3L6 12.3zM9.3 4.4l2.3 2.3" /></svg>
    </button>
    <GoTo {machine} label="Go to a byte, by name or address" onplace={(address, bank) => page.goTo(address, bank)} />
  </div>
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
    {#each lines as { start, bytes, text }, row (row)}
      <div class={["line", { spelled }]} role="row" style:--across={across}>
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
              class={[use, { chosen: address === page.selected, marked: page.isMarked(address) }]}
              tabindex={address === page.selected ? 0 : -1}
              aria-label="{hex4(address)} is {value}"
              aria-selected={address === page.selected}
              data-address={hex4(address)}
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
    grid-template-columns: 5ch repeat(var(--across), minmax(0, 1fr));
    height: var(--row);
    line-height: var(--row);
  }

  .spelled {
    grid-template-columns: 5ch repeat(var(--across), minmax(0, 1fr)) calc(var(--across) * 1ch + 1.5ch);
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
