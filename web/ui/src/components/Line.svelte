<script lang="ts">
  import type { About } from "../lib/chips";
  import type { Machine } from "../lib/machine.svelte";
  import { blocksOf, CYCLES, describeCycle, lineOf, type Block } from "../lib/video";
  import Named from "./Named.svelte";

  let { machine }: { machine: Machine } = $props();

  /** The cycle someone chose, or null to stay with the one that ran last. */
  let chosen: number | null = $state(null);
  let strip: HTMLDivElement;

  const now = $derived.by(() => {
    machine.steady;
    const { c64 } = machine;
    const { vic } = c64;
    const cycle = chosen ?? vic.cycle;
    return {
      vic,
      cycle,
      line: lineOf(vic, cycle),
      blocks: blocksOf(vic),
      words: describeCycle(c64, cycle),
    };
  });

  const ROWS = [
    { row: "first", who: "Chip, ", name: "1st half" },
    { row: "second", who: "Chip, ", name: "2nd half" },
    { row: "processor", who: "", name: "Processor" },
  ] as const;

  /** What the blocks mean, for those whose label is short. */
  const KEY: { kind: Block["kind"]; label: string; text: string; about?: About }[] = [
    { kind: "sprite", label: "0", text: "sprite, by number", about: { id: "c64/sprite" } },
    { kind: "refresh", label: "r", text: "keeps memory fresh" },
    { kind: "nothing", label: "", text: "nothing" },
  ];

  const clamp = (cycle: number) => Math.min(Math.max(cycle, 1), CYCLES);

  /** The arrow keys go along the line, and Escape back to where the processor is. */
  function keyDown(event: KeyboardEvent) {
    const steps: Record<string, number> = {
      ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1, PageDown: -8, PageUp: 8, Home: -CYCLES, End: CYCLES,
    };
    if (event.key === "Escape") chosen = null;
    else if (event.key in steps) chosen = clamp(now.cycle + steps[event.key]);
    else return;
    event.preventDefault();
  }

  function point(event: PointerEvent) {
    if (event.type === "pointerdown") strip.setPointerCapture(event.pointerId);
    else if (!strip.hasPointerCapture(event.pointerId)) return;
    const { left, width } = strip.getBoundingClientRect();
    chosen = clamp(Math.floor(((event.clientX - left) / width) * CYCLES) + 1);
  }
</script>

<section class="panel" aria-label="Line">
  <div class="heading">
    <h2 data-explain="debugger/line">Line</h2>
    <p class="where"><Named name="Line {now.line}, cycle {now.cycle} of {CYCLES}" about={{ id: "c64/line" }} /></p>
    <div class="steps">
      <button class="small" aria-label="The cycle before" disabled={now.cycle === 1} onclick={() => (chosen = now.cycle - 1)}>‹</button>
      <button class="small" aria-label="The cycle after" disabled={now.cycle === CYCLES} onclick={() => (chosen = now.cycle + 1)}>›</button>
      <button class="small" aria-pressed={chosen === null} onclick={() => (chosen = null)}>Follow</button>
    </div>
  </div>
  <div class="chart">
    <div class="names" aria-hidden="true">
      {#each ROWS as { row, who, name } (row)}<span><span class="who">{who}</span>{name}</span>{/each}
    </div>
    <div
      class="strip"
      bind:this={strip}
      role="slider"
      tabindex="0"
      aria-label="Cycle of the line"
      aria-valuemin="1"
      aria-valuemax={CYCLES}
      aria-valuenow={now.cycle}
      aria-valuetext="Cycle {now.cycle}. The chip's first half: {now.words.first} Second half: {now.words.second} The processor: {now.words.processor}"
      onkeydown={keyDown}
      onpointerdown={point}
      onpointermove={point}
    >
      {#each ROWS as { row } (row)}
        <div class="lane">
          {#each now.blocks[row] as { kind, label, from, cycles, old } (from)}
            <span class={["block", kind, { old }]} style:grid-column="{from} / span {cycles}">
              {#if label.length === 1 ? cycles > 1 : cycles > label.length}{label}{/if}
            </span>
          {/each}
        </div>
      {/each}
      <span class="now" style:left="{((now.cycle - 1) / CYCLES) * 100}%" style:width="{100 / CYCLES}%"></span>
    </div>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scrolls" role="group" aria-label="This cycle in words" tabindex="0">
    <dl>
      <div><dt>First half</dt> <dd>{now.words.first}</dd></div>
      <div><dt>Second half</dt> <dd>{now.words.second}</dd></div>
      <div><dt><Named name="Processor" about={{ id: "c64/bad-line" }} /></dt> <dd>{now.words.processor}</dd></div>
    </dl>
    <p class="key">
      {#each KEY as { kind, label, text, about } (kind)}
        <span><i class={["block", kind]} aria-hidden="true">{label}</i> <Named name={text} {about} /></span>
      {/each}
      <span><i class="block dots old" aria-hidden="true"></i> pale: not reached yet, so from the line before</span>
    </p>
    {#if machine.running}<p class="key">Pause, and step by Cycle to go along the line.</p>{/if}
  </div>
</section>

<style>
  .heading {
    align-items: center;
    column-gap: 0.5rem;
  }

  .where {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  /* Room for the longest, so that the buttons don't move to and fro. */
  .where::after {
    display: block;
    height: 0;
    overflow: hidden;
    content: "Line 311, cycle 63 of 63";
    content: "Line 311, cycle 63 of 63" / "";
    visibility: hidden;
  }

  .steps {
    display: flex;
    gap: 0.25rem;
  }

  /* So that all of it fits on one row with wide letters. */
  .steps button {
    padding: 0 0.5rem;
  }

  :global(.wide) .scrolls {
    min-height: calc(1.5 * var(--row));
  }

  .chart {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0 0.5rem;
    margin-bottom: 0.25rem;
    font-size: 0.75rem;
    line-height: 1.25rem;
  }

  .names {
    display: grid;
    color: var(--muted);
    white-space: nowrap;
  }

  .panel {
    container-type: inline-size;
  }

  .strip {
    position: relative;
    border-radius: 4px;
    cursor: crosshair;
    touch-action: pan-y;
    user-select: none;
  }

  .lane {
    display: grid;
    grid-template-columns: repeat(63, minmax(0, 1fr));
    height: 1.25rem;
    padding: 1px 0;
  }

  .block {
    overflow: hidden;
    border-right: 1px solid var(--surface);
    border-radius: 2px;
    background: var(--fill);
    color: var(--text);
    font-size: 0.6875rem;
    font-style: normal;
    line-height: 1.125rem;
    letter-spacing: -0.02em;
    text-align: center;
    white-space: nowrap;
  }

  .dots {
    --fill: color-mix(in srgb, var(--read) 34%, var(--surface));
  }

  .row {
    --fill: color-mix(in srgb, var(--written) 38%, var(--surface));
  }

  .sprite {
    --fill: color-mix(in srgb, var(--ran) 38%, var(--surface));
  }

  .refresh {
    --fill: var(--dot);
  }

  .nothing,
  .runs {
    --fill: var(--sunken);
  }

  .runs {
    color: var(--muted);
  }

  .waits {
    --fill: repeating-linear-gradient(135deg, var(--dot) 0 3px, var(--sunken) 3px 6px);
  }

  .old {
    opacity: 0.45;
  }

  /* The cycle that the words are about. */
  .now {
    position: absolute;
    top: -2px;
    bottom: -2px;
    border: 2px solid var(--text);
    border-radius: 3px;
    box-sizing: content-box;
    margin-left: -2px;
    pointer-events: none;
  }

  /* The strip needs all the width it can get. */
  @container (max-width: 26rem) {
    .who {
      display: none;
    }
  }

  /* Where the page scrolls there is height to spare, so the names can go above. */
  @media (max-width: 63.99rem) {
    .who {
      display: inline;
    }

    .chart {
      position: relative;
      grid-template-columns: minmax(0, 1fr);
    }

    /* Over the mark for the cycle, which would strike them through. */
    .names {
      position: absolute;
      z-index: 1;
      inset: 0 0 auto;
      pointer-events: none;
    }

    .names > span,
    .lane {
      height: 2.375rem;
    }

    .names > span {
      line-height: 1.0625rem;
      background: linear-gradient(var(--surface) 1.0625rem, transparent 0);
    }

    .lane {
      padding-top: 1.0625rem;
    }
  }

  dt,
  dd {
    display: inline;
  }

  dt {
    margin-right: 0.25rem;
    font-weight: 600;
  }

  .key {
    color: var(--muted);
  }

  .key {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1rem;
    margin-top: 0.375rem;
    font-size: 0.75rem;
  }

  .key .block {
    display: inline-block;
    width: 1.125rem;
    height: 1.125rem;
    vertical-align: middle;
  }
</style>
