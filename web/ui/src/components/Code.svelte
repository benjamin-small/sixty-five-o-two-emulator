<script lang="ts">
  import { untrack } from "svelte";
  import { describePlace, isAtLine } from "../lib/breakpoints";
  import { hex2, hex4 } from "../lib/hex";
  import { arrowsFor, DATA, describeItem, noteFor } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowHeight } from "../lib/rows";
  import { act, letterFor } from "../lib/shortcuts";
  import Assembly from "./Assembly.svelte";
  import GoTo from "./GoTo.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 10;
  const id = $props.id();
  let list: HTMLDivElement;
  let goTo: GoTo;
  let height = $state(FEWEST * rowHeight());
  /** Whether a mouse is over the list. It stays still then, to be clicked. */
  let pointing = $state(false);
  /** What to tell a screen reader after a key press. */
  let said = $state("");

  const layout = $derived(page.listing);

  /** A row's size as it is on the page, which larger text changes. */
  let sample: DOMRectReadOnly | undefined = $state();
  const tall = $derived(sample?.height || rowHeight());
  // Every row is as high as the next, so only those in view need to exist.
  const down = $derived(Math.max(1, Math.floor(height / tall)));
  const lowest = $derived(Math.max(0, layout.rows * tall - height));
  const scrolled = $derived(Math.min(Math.max(layout.rowOf(page.code.first) * tall + page.code.above, 0), lowest));
  const first = $derived(Math.floor(scrolled / tall));

  /** Where the processor is. */
  const at = $derived(machine.look.at);
  const chosen = $derived(page.code.line === null ? null : layout.rowOf(page.code.line));

  const rows = $derived.by(() => {
    machine.steady;
    const { computer, heat, breakpoints } = machine;
    const now = layout.rowOf(computer.currentInstruction());
    const count = Math.min(down + 2, layout.rows - first);
    const lines = Array.from({ length: count }, (_, index) => layout.read(computer, first + index));
    return lines.map((line, index) => {
      const row = first + index;
      // One can be at any byte in a row of data.
      const end = line.isCode ? line.address : line.address + line.bytes.length - 1;
      const bank = computer.bankAt(line.address);
      const here = breakpoints.filter(
        (it) => it.when === "run" && it.first <= end && line.address <= it.last && (it.bank ?? bank) === bank,
      );
      const on = here.find((it) => it.enabled);
      return {
        ...line,
        row,
        now: row === now,
        // The one above may be out of view.
        note: noteFor(line, lines[index - 1] ?? (row > 0 ? layout.read(computer, row - 1) : null), computer, layout),
        // The byte that was chosen, if it isn't the first
        within: row === chosen ? wantedIn(row) - line.address : 0,
        ran: heat.fetches[line.address],
        // The one that a click beside the row takes away
        stopsAt: here.find((it) => it.first === it.last)?.first,
        stop: on ? (on.condition ? "sometimes" : "always") : here.length > 0 ? "off" : "",
      };
    });
  });

  /** With X or Y, an instruction can use any byte of a list. While paused at one, say which. */
  const exactly = $derived.by(() => {
    machine.steady;
    return machine.running || machine.lookingAt !== null ? "" : describeItem(machine.computer, machine.names);
  });
  const arrows = $derived(arrowsFor(rows, first, layout));
  /** The row whose arrow stands out. */
  const pointer = $derived(chosen ?? rows.find(({ now }) => now)?.row);
  /** The most arrows side by side that there is room for. */
  const LANES = 4;
  /** How far each is from the next, and from the code, in pixels. */
  const LANE = 7;
  const drawn = $derived(
    arrows.map(({ from, to, lane }) => {
      const [start, end] = [from, to].map((row) => (row - first + 0.5) * tall);
      const left = (LANES - Math.min(lane, LANES - 1)) * LANE - 2;
      return { from, line: `M${LANES * LANE + 6} ${start}H${left}V${end}H${LANES * LANE + 2}`, end, isPointed: from === pointer };
    }),
  );

  /**
   * The address someone chose in a row. In a row of data that can be any byte,
   * as it may turn out to be code once it runs.
   */
  function wantedIn(row: number): number {
    const start = layout.starts[row];
    return layout.kinds[start] === DATA ? page.code.line! : start;
  }

  /** The line that the buttons are about. While it runs, that must be chosen. */
  const subject = $derived.by(() => {
    if (chosen !== null) return wantedIn(chosen);
    return machine.running || !page.code.following ? null : at;
  });
  const pausesHere = $derived(subject !== null && machine.breakpoints.some((it) => isAtLine(it, subject, machine.bankAt(subject))));

  $effect(() => {
    // Whatever that depends on.
    machine.running;
    machine.names;
    machine.look;
    untrack(() => page.keepUp());
  });

  // Follow the processor, unless a mouse is about to click something.
  $effect(() => {
    machine.steady;
    if (!page.code.following || (pointing && machine.running)) return;
    const row = layout.rowOf(machine.computer.currentInstruction());
    untrack(() => bringIntoView(row));
  });

  $effect(() => {
    if (page.wanted === null) return;
    const row = layout.rowOf(page.wanted);
    page.wanted = null;
    untrack(() => bringIntoView(row));
  });

  // When there is less room, keep the line that matters in view, if it was.
  let before = untrack(() => ({ height, tall }));
  $effect(() => {
    const now = { height, tall };
    untrack(() => {
      const row = chosen ?? (page.code.following ? layout.rowOf(at) : null);
      if (row !== null && fits(row, before.height, before.tall)) bringIntoView(row);
      before = now;
    });
  });

  // Move the list itself to where it should be.
  $effect(() => {
    // It has to be this long first.
    layout;
    if (Math.abs(list.scrollTop - scrolled) >= 1) list.scrollTop = scrolled;
  });

  function onscroll() {
    if (Math.abs(list.scrollTop - scrolled) < 1) return;
    const row = Math.min(Math.floor(list.scrollTop / tall), layout.rows - 1);
    // Someone moved it, so stay there.
    const start = layout.starts[row];
    page.code = { ...page.code, following: false, first: start, above: list.scrollTop - layout.rowOf(start) * tall };
  }

  const hexes = (bytes: Uint8Array) => Array.from(bytes, hex2).join(" ");

  function startAt(row: number) {
    const top = Math.max(0, row);
    page.code = { ...page.code, first: layout.starts[top], above: layout.isName(top) ? -tall : 0 };
  }

  /** Whether a row can be seen, with the list and its rows this high. */
  function fits(row: number, height: number, tall: number): boolean {
    const top = Math.min(layout.rowOf(page.code.first) * tall + page.code.above, Math.max(0, layout.rows * tall - height));
    // Not off by less than a pixel.
    return 0.5 + row * tall >= top && (row + 1) * tall <= top + height;
  }

  const isInView = (row: number) => fits(row, height, tall);

  /** If a row isn't in view, put it a third of the way down. */
  function bringIntoView(row: number) {
    if (!isInView(row)) startAt(row - Math.floor(down / 3));
  }

  function toggle(address: number) {
    const place = describePlace(machine, address);
    said = machine.toggleBreakpoint(address) ? `Will pause at ${place}.` : `Will no longer pause at ${place}.`;
  }

  /** Go somewhere, and on with the keys from there. */
  function goToPlace(address: number, bank: number | null) {
    page.goToCode(address, bank);
    list.focus({ preventScroll: true });
  }

  /** Go to the address that the chosen line names. */
  function followJump() {
    if (chosen === null) return;
    const { target } = layout.read(machine.computer, chosen);
    if (target === null) return;
    page.goToCode(target);
    said = `Now at ${describePlace(machine, target)}.`;
  }

  function click(event: MouseEvent) {
    const target = event.target as HTMLElement;
    const line = target.closest<HTMLElement>("[data-line]");
    if (!line) return;
    if (target.closest(".names")) return followJump();
    if (target.closest(".name")) return page.choose(Number(line.dataset.line));
    const address = Number(line.dataset.line);
    page.choose(address);
    // In a row of data, the breakpoint can be at another byte.
    if (target.closest(".gutter")) toggle(rows.find((it) => it.address === address)?.stopsAt ?? address);
  }

  /** Choose a row, scrolling no further than it takes. */
  function choose(row: number) {
    let to = Math.min(Math.max(row, 0), layout.rows - 1);
    // A name goes with what is under it, so going up passes over it.
    if (layout.isName(to)) to += chosen !== null && to < chosen && to > 0 ? -1 : 1;
    page.choose(layout.starts[to]);
    // With its name, if it has one.
    const top = to > 0 && layout.isName(to - 1) ? to - 1 : to;
    if (!isInView(to)) startAt(to < first + 1 ? top : to - down + 1);
  }

  function keyDown(event: KeyboardEvent) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const steps: Record<string, number> = { ArrowUp: -1, ArrowDown: 1, PageUp: -down, PageDown: down };
    const now = layout.rowOf(at);
    const command = letterFor(event);
    if (command) act(machine, command, event.repeat);
    else if (event.key in steps) choose(chosen !== null ? chosen + steps[event.key] : isInView(now) ? now : first);
    else if (event.key === "Home") choose(0);
    else if (event.key === "End") choose(layout.rows - 1);
    else if (event.key === "Enter") followJump();
    else if (event.key.toLowerCase() === "b" && subject !== null) toggle(subject);
    else if (event.key.toLowerCase() === "u" && chosen !== null && !machine.lockedUp) machine.runTo(subject!);
    else if (event.key.toLowerCase() === "g") goTo.focus();
    else if (event.key === "Escape") page.follow();
    else return;
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Code">
  <div class="heading">
    <h2>Code</h2>
    <GoTo bind:this={goTo} {machine} label="Go to a line, by name or address" onplace={goToPlace} />
    <button class="small arrow" aria-label="Back to where you were" title="Back to where you were"
      disabled={!page.canGoBack} onclick={() => page.goBack()}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M13 8H3m4-4L3 8l4 4" /></svg>
    </button>
    <button class="small arrow" aria-label="Forward again" title="Forward again"
      disabled={!page.canGoForward} onclick={() => page.goForward()}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 8h10M9 4l4 4-4 4" /></svg>
    </button>
    <span class="break"></span>
    <button
      class="small"
      title="Keep the instruction that is running in view"
      aria-pressed={page.code.following}
      onclick={() => (page.code.following ? page.choose(null) : page.follow())}>Follow</button>
    <span class="space"></span>
    <button
      class="small"
      title="Pause whenever the chosen line is about to run"
      aria-pressed={pausesHere}
      disabled={subject === null}
      onclick={() => toggle(subject!)}>Pause here</button>
    <button
      class="small"
      title="Run until the chosen line is next, then pause. From that line, it goes once around to it."
      disabled={chosen === null || machine.lockedUp}
      onclick={() => machine.runTo(subject!)}>Run to here</button>
  </div>
  <p class="unseen" role="status">{said}</p>
  <div class="sample" aria-hidden="true" bind:contentRect={sample}></div>
  <div
    class="rows"
    style:--rows={FEWEST}
    bind:this={list}
    bind:clientHeight={height}
    {onscroll}
    role="listbox"
    tabindex="0"
    aria-label="All of memory as code. Arrow keys choose a line, Enter goes to the address it names, B makes it pause there. The Keys button lists more."
    aria-activedescendant={rows.some(({ row }) => row === chosen) ? `${id}-${chosen}` : undefined}
    onclick={click}
    onkeydown={keyDown}
    onpointerenter={(event) => (pointing = event.pointerType === "mouse")}
    onpointerleave={() => (pointing = false)}
  >
    <div class="whole" style:height="{layout.rows * tall}px" style:padding-top="{first * tall}px" role="presentation">
      {#each rows as { row, address, label, bytes, text, isName, isCode, target, within, now, ran, stop, note } (row)}
        {#if isName}
          <!-- The line under it says this too, to those who hear it. -->
          <div class="name" role="presentation" data-line={address}><span aria-hidden="true">{label}</span></div>
        {:else}
        <div
          class={["line", { now, data: !isCode }]}
          role="option"
          id="{id}-{row}"
          aria-selected={row === chosen}
          aria-current={now || undefined}
          aria-setsize={layout.lines[layout.rows - 1] + 1}
          aria-posinset={layout.lines[row] + 1}
          data-line={address}
        >
          <span class="gutter" title={stop ? "Don't pause here" : "Pause here"}>
            <span class={["dot", stop]}></span>
            {#if stop}<span class="unseen">Breakpoint{stop === "off" ? ", off" : ""}</span>{/if}
          </span>
          <span class="ran" style:opacity={ran}></span>
          <span class="arrows">{#if label}<span class="label unseen">{label}</span>{/if}</span>
          <span class="address">{hex4(address)}</span>
          <span class="bytes"
            >{#if within > 0}{hexes(bytes.subarray(0, within))} <b title={hex4(address + within)}
                >{hex2(bytes[within])}</b
              > {hexes(bytes.subarray(within + 1))}{:else}{hexes(bytes)}{/if}</span
          >
          {#if !isCode}
            <span class="text">{text}</span>
          {:else if row === chosen && target !== null}
            <span class="text names" title="Go there. Enter does the same."><Assembly {text} /></span>
          {:else}
            <span class="text"><Assembly {text} /></span>
          {/if}
          {#if now && exactly}<span class="note"><mark>{exactly}</mark></span>
          {:else if isCode}<span class="note">{note}</span>{/if}
        </div>
        {/if}
      {/each}
      <svg class="jumps" style:top="{first * tall}px" width={LANES * LANE + 8} height={rows.length * tall} aria-hidden="true">
        {#each drawn as { from, line, end, isPointed } (from)}
          <g class={{ pointed: isPointed }}>
            <path d={line} />
            <path class="head" d="M{LANES * LANE + 6} {end}l-5 -3.5v7z" />
          </g>
        {/each}
      </svg>
    </div>
  </div>
</section>

<style>
  .panel {
    --side: 0px;
    container-type: inline-size;
    padding-right: 0;
    padding-left: 0;
  }

  .heading {
    flex-wrap: nowrap;
    align-items: center;
    gap: 0.375rem;
    padding: 0 0.75rem 0 1.125rem;
  }

  .heading > button {
    padding: 0 0.5rem;
  }

  .space {
    flex: 1;
  }

  .break {
    display: none;
  }

  .arrow path {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .rows {
    overflow-y: scroll;
    overscroll-behavior: contain;
    font-family: var(--mono);
  }

  .rows:focus-visible {
    outline-offset: -3px;
  }

  .sample {
    position: absolute;
    height: var(--row);
  }

  .whole {
    position: relative;
  }

  .line,
  .name {
    display: grid;
    grid-template-columns: 1.375rem 0.1875rem 2.25rem 4.5ch 9ch minmax(16ch, 24ch) minmax(0, 1fr);
    gap: 0 0.5rem;
    height: var(--row);
    padding-right: 0.5rem;
    line-height: var(--row);
    white-space: nowrap;
    cursor: default;
  }

  .name span {
    grid-column: 4 / -1;
    overflow: hidden;
    color: var(--ran);
    font-weight: 600;
    text-overflow: ellipsis;
  }

  .arrows {
    position: relative;
  }

  .jumps {
    position: absolute;
    left: 2.25rem;
    pointer-events: none;
  }

  .jumps path {
    fill: none;
    stroke: var(--muted);
    opacity: 0.55;
  }

  .jumps .head {
    fill: var(--muted);
    stroke: none;
  }

  .pointed path {
    stroke: var(--accent);
    stroke-width: 1.75;
    opacity: 1;
  }

  .pointed .head {
    fill: var(--accent);
  }

  mark {
    padding: 0 0.3em;
    border-radius: 4px;
    background: var(--lit);
    color: var(--text);
  }

  .note {
    overflow: hidden;
    color: var(--muted);
    text-overflow: ellipsis;
  }

  .gutter {
    display: grid;
    place-items: center;
    margin-right: -0.5rem;
    cursor: pointer;
  }

  .dot {
    width: 0.75rem;
    height: 0.75rem;
    border: 2px solid var(--stop);
    border-radius: 50%;
    opacity: 0;
  }

  .always,
  .sometimes,
  .off {
    opacity: 1;
  }

  .always {
    background: var(--stop);
  }

  .sometimes {
    border-width: 4px;
  }

  .gutter:hover .dot:not(.always, .sometimes, .off) {
    opacity: 0.5;
  }

  .ran {
    align-self: stretch;
    margin: 2px 0;
    border-radius: 2px;
    background: var(--ran);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .address,
  .bytes {
    color: var(--muted);
  }

  .now {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .now .text {
    font-weight: 600;
  }

  /* Eight bytes don't fit where an instruction's do, so they get its place too. */
  .data {
    grid-template-columns: 1.375rem 0.1875rem 2.25rem 4.5ch 24ch minmax(0, 1fr);
  }

  .data .bytes {
    color: var(--read);
  }

  /* The byte someone went to */
  .bytes b {
    border-radius: 3px;
    outline: 1px solid var(--muted);
    outline-offset: 1px;
  }

  .data .text {
    color: var(--muted);
    white-space: pre;
  }

  .names {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
    cursor: pointer;
  }

  .line[aria-selected="true"] {
    box-shadow: inset 0 0 0 1px var(--muted);
  }

  /* The instruction says the same as its bytes. */
  @container (max-width: 34rem) {
    .line:not(.data),
    .name {
      grid-template-columns: 1.375rem 0.1875rem 2.25rem 4.5ch minmax(16ch, 24ch) minmax(0, 1fr);
    }

    .line:not(.data) .bytes {
      display: none;
    }
  }

  /* Then the header takes two lines. */
  @container (max-width: 36rem) {
    .heading {
      flex-wrap: wrap;
    }

    .heading > :global(form) {
      flex: 1;
    }

    .break {
      display: block;
      flex-basis: 100%;
    }
  }

  @container (max-width: 24rem) {
    .data .bytes {
      word-spacing: -0.4ch;
    }

    .data {
      grid-template-columns: 1.375rem 0.1875rem 2.25rem 4.5ch 21ch minmax(0, 1fr);
    }
  }
</style>
