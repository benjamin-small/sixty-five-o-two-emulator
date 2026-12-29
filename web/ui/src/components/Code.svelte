<script lang="ts">
  import { untrack } from "svelte";
  import { describePlace, isAtLine } from "../lib/breakpoints";
  import { hex2, hex4 } from "../lib/hex";
  import { DATA, layOut, type Layout } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowHeight } from "../lib/rows";
  import { act, letterFor } from "../lib/shortcuts";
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

  let last: Layout | undefined;
  /** Where each row starts. The same object until something moves. */
  const layout = $derived.by(() => {
    machine.steady;
    return (last = layOut(machine.computer, machine.names, last));
  });

  /** A row's size as it is on the page, which larger text changes. */
  let sample: DOMRectReadOnly | undefined = $state();
  const tall = $derived(sample?.height || rowHeight());
  // Every row is as high as the next, so only those in view need to exist.
  const down = $derived(Math.max(1, Math.floor(height / tall)));
  const lowest = $derived(Math.max(0, layout.rows * tall - height));
  const scrolled = $derived(Math.min(layout.rowOf(page.code.first) * tall + page.code.above, lowest));
  const first = $derived(Math.floor(scrolled / tall));

  /** Where the processor is. */
  const at = $derived(machine.look.at);
  const chosen = $derived(page.code.line === null ? null : layout.rowOf(page.code.line));

  const rows = $derived.by(() => {
    machine.steady;
    const { computer, heat, breakpoints } = machine;
    const now = layout.rowOf(computer.currentInstruction());
    const count = Math.min(down + 2, layout.rows - first);
    return Array.from({ length: count }, (_, index) => {
      const row = first + index;
      const line = layout.read(computer, row);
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
        // The byte that was chosen, if it isn't the first
        within: row === chosen ? wantedIn(row) - line.address : 0,
        ran: heat.fetches[line.address],
        // The one that a click beside the row takes away
        stopsAt: here.find((it) => it.first === it.last)?.first,
        stop: on ? (on.condition ? "sometimes" : "always") : here.length > 0 ? "off" : "",
      };
    });
  });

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
    page.code = { ...page.code, following: false, first: layout.starts[row], above: list.scrollTop - row * tall };
  }

  const hexes = (bytes: Uint8Array) => Array.from(bytes, hex2).join(" ");

  function startAt(row: number) {
    page.code = { ...page.code, first: layout.starts[Math.max(0, row)], above: 0 };
  }

  /** Whether a row can be seen, with the list and its rows this high. */
  function fits(row: number, height: number, tall: number): boolean {
    const top = Math.min(layout.rowOf(page.code.first) * tall + page.code.above, Math.max(0, layout.rows * tall - height));
    return row * tall >= top && (row + 1) * tall <= top + height;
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
    const address = Number(line.dataset.line);
    page.choose(address);
    // In a row of data, the breakpoint can be at another byte.
    if (target.closest(".gutter")) toggle(rows.find((it) => it.address === address)?.stopsAt ?? address);
  }

  /** Choose a row, scrolling no further than it takes. */
  function choose(row: number) {
    const to = Math.min(Math.max(row, 0), layout.rows - 1);
    page.choose(layout.starts[to]);
    if (!isInView(to)) startAt(to < first + 1 ? to : to - down + 1);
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
    <div style:height="{layout.rows * tall}px" style:padding-top="{first * tall}px" role="presentation">
      {#each rows as { row, address, label, bytes, text, isCode, target, within, now, ran, stop } (row)}
        <div
          class={["line", { now, data: !isCode, unnamed: !label }]}
          role="option"
          id="{id}-{row}"
          aria-selected={row === chosen}
          aria-current={now || undefined}
          aria-setsize={layout.rows}
          aria-posinset={row + 1}
          data-line={address}
        >
          <span class="gutter" title={stop ? "Don't pause here" : "Pause here"}>
            <span class={["dot", stop]}></span>
            {#if stop}<span class="unseen">Breakpoint{stop === "off" ? ", off" : ""}</span>{/if}
          </span>
          <span class="ran" style:opacity={ran}></span>
          <span class="label" title={label}>{label}</span>
          <span class="address">{hex4(address)}</span>
          <span class="bytes"
            >{#if within > 0}{hexes(bytes.subarray(0, within))} <b title={hex4(address + within)}
                >{hex2(bytes[within])}</b
              > {hexes(bytes.subarray(within + 1))}{:else}{hexes(bytes)}{/if}</span
          >
          {#if row === chosen && target !== null}
            <!-- Every mnemonic has three letters. -->
            <span class="text"
              >{text.slice(0, 4)}<span class="names" title="Go there. Enter does the same.">{text.slice(4)}</span></span
            >
          {:else}
            <span class="text">{text}</span>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</section>

<style>
  .panel {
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

  .line {
    position: relative;
    display: grid;
    grid-template-columns: 1.75rem 0.25rem minmax(0, 11rem) 4.5ch 9ch 1fr;
    gap: 0 0.75rem;
    height: var(--row);
    padding-right: 0.5rem;
    line-height: var(--row);
    white-space: nowrap;
    cursor: default;
  }

  .gutter {
    display: grid;
    place-items: center;
    margin-right: -0.75rem;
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

  .label,
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .label {
    color: var(--ran);
    font-weight: 600;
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
    grid-template-columns: 1.75rem 0.25rem minmax(0, 11rem) 4.5ch auto minmax(0, 1fr);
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

  @container (max-width: 34rem) {
    .line {
      grid-template-columns: 1.5rem 0.25rem minmax(0, 8.5rem) 4.5ch 1fr;
      gap: 0 0.5rem;
    }

    .gutter {
      margin-right: -0.5rem;
    }

    .line:not(.data) .bytes {
      display: none;
    }

    /* Beside the bytes there is room for a name or the characters. */
    .data {
      grid-template-columns: 1.5rem 0.25rem minmax(0, 1fr) 4.5ch auto;
    }

    .data.unnamed {
      grid-template-columns: 1.5rem 0.25rem 4.5ch auto minmax(0, 1fr);
    }

    .data:not(.unnamed) .text,
    .unnamed.data .label {
      display: none;
    }

    .data .bytes {
      word-spacing: -0.4ch;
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
    .line:not(.data) {
      grid-template-columns: 1.5rem 0.25rem minmax(0, 6.5rem) 4.5ch 1fr;
    }
  }
</style>
