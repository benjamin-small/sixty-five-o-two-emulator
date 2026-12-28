<script lang="ts">
  import { untrack } from "svelte";
  import { describePlace, isAtLine } from "../lib/breakpoints";
  import { hex2, hex4 } from "../lib/hex";
  import { listing, named } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowsIn } from "../lib/rows";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 7;
  const id = $props.id();
  let height = $state(0);
  let first: number | null = null;
  /** Whether a mouse is over the list. It stays still then, to be clicked. */
  let pointing = $state(false);
  /** What to tell a screen reader after a key press. */
  let said = $state("");

  const down = $derived(rowsIn(height, FEWEST));
  /** Where the processor is. */
  const at = $derived(machine.look.at);

  const view = $derived.by(() => {
    machine.steady;
    const { c64, names, heat, breakpoints } = machine;
    const now = c64.currentInstruction();
    const still = pointing && machine.running && page.line === null && first !== null;
    const lines = still
      ? c64.disassemble(first!, down).map((line) => named(line, names))
      : listing(c64, names, page.line ?? now, down, first);
    first = lines[0].address;
    return {
      where: names.whereIs(page.line ?? now, c64.regions()),
      lines: lines.map((line) => {
        const here = breakpoints.filter((it) => it.when === "run" && it.first <= line.address && line.address <= it.last);
        const on = here.find((it) => it.enabled);
        return {
          ...line,
          now: line.address === now,
          ran: heat.fetches[line.address],
          stop: on ? (on.condition ? "sometimes" : "always") : here.length > 0 ? "off" : "",
        };
      }),
    };
  });

  /** The line that the buttons are about. While it runs, that must be chosen. */
  const subject = $derived(page.line ?? (machine.running ? null : at));
  const pausesHere = $derived(subject !== null && machine.breakpoints.some((it) => isAtLine(it, subject)));

  // Whenever it pauses or steps, go to where it is.
  $effect(() => {
    at;
    if (!machine.running) untrack(() => (page.line = null));
  });

  // A line of one program means nothing in the next.
  $effect(() => {
    machine.names;
    return () => (page.line = null);
  });

  function toggle(address: number) {
    const place = describePlace(machine, address);
    said = machine.toggleBreakpoint(address) ? `Will pause at ${place}.` : `Will no longer pause at ${place}.`;
  }

  function click(event: MouseEvent) {
    const target = event.target as HTMLElement;
    const line = target.closest<HTMLElement>("[data-line]");
    if (!line) return;
    const address = Number(line.dataset.line);
    page.line = address;
    if (target.closest(".gutter")) toggle(address);
  }

  /** Choose the line so many rows from the chosen one. */
  function move(by: number) {
    const { lines } = view;
    const from = lines.findIndex(({ address }) => address === (page.line ?? at));
    if (page.line === null || from < 0) {
      page.line = from < 0 ? lines[0].address : at;
      return;
    }
    let to = from + by;
    if (to < 0) {
      // Read the lines before the first one.
      const { c64, names } = machine;
      const before = listing(c64, names, lines[0].address, 2 * down, null);
      const start = before.findIndex(({ address }) => address === lines[0].address) + to;
      page.line = before[Math.max(0, start)].address;
      first = page.line;
      return;
    }
    if (to >= lines.length) {
      const last = 0x10000;
      const all = machine.c64.disassemble(lines[0].address, to + 1).filter(({ address }) => address < last);
      to = all.length - 1;
      first = all[Math.max(0, to - down + 1)].address;
      page.line = all[to].address;
      return;
    }
    page.line = lines[to].address;
  }

  function keyDown(event: KeyboardEvent) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const steps: Record<string, number> = { ArrowUp: -1, ArrowDown: 1, PageUp: -down, PageDown: down };
    if (event.key in steps) move(steps[event.key]);
    else if (event.key.toLowerCase() === "b" && subject !== null) toggle(subject);
    else if (event.key === "Escape" && page.line !== null) page.line = null;
    else return;
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Code">
  <div class="heading">
    <h2>Code</h2>
    <p>{view.where}</p>
    <button
      class="small"
      title="Keep the instruction that is running in view"
      aria-pressed={page.line === null}
      onclick={() => (page.line = page.line === null ? at : null)}>Follow</button>
    <button
      class="small"
      title="Pause whenever the chosen line is about to run"
      aria-pressed={pausesHere}
      disabled={subject === null}
      onclick={() => toggle(subject!)}>Pause here</button>
    <button
      class="small"
      title="Run until the chosen line is next, then pause. From that line, it goes once around to it."
      disabled={page.line === null || machine.lockedUp}
      onclick={() => machine.runTo(page.line!)}>Run to here</button>
  </div>
  <p class="unseen" role="status">{said}</p>
  <div
    class="rows"
    style:--rows={FEWEST}
    bind:clientHeight={height}
    role="listbox"
    tabindex="0"
    aria-label="Lines of code. Arrow keys choose one, B makes it pause there."
    aria-activedescendant={page.line === null ? undefined : `${id}-${page.line}`}
    onclick={click}
    onkeydown={keyDown}
    onpointerenter={(event) => (pointing = event.pointerType === "mouse")}
    onpointerleave={() => (pointing = false)}
  >
    {#each view.lines as { address, label, bytes, text, now, ran, stop }, row (row)}
      <div
        class={["line", { now }]}
        role="option"
        id="{id}-{address}"
        aria-selected={address === page.line}
        aria-current={now || undefined}
        data-line={address}
      >
        <span class="gutter" title={stop ? "Don't pause here" : "Pause here"}>
          <span class={["dot", stop]}></span>
          {#if stop}<span class="unseen">Breakpoint{stop === "off" ? ", off" : ""}</span>{/if}
        </span>
        <span class="ran" style:opacity={ran}></span>
        <span class="label">{label}</span>
        <span class="address">{hex4(address)}</span>
        <span class="bytes">{Array.from(bytes, hex2).join(" ")}</span>
        <span class="text">{text}</span>
      </div>
    {/each}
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
    gap: 0.5rem;
    padding: 0 0.75rem 0 1.125rem;
  }

  .heading p {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rows {
    font-family: var(--mono);
  }

  .rows:focus-visible {
    outline-offset: -3px;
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

    .bytes {
      display: none;
    }
  }

  @container (max-width: 24rem) {
    .heading {
      flex-wrap: wrap;
      justify-content: start;
      row-gap: 0.375rem;
    }

    .heading p {
      flex-basis: 50%;
    }
  }
</style>
