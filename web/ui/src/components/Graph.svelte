<!--
  A routine as blocks of instructions, with lines for where the processor can go from each.
  What is in a block comes from the library, and where to draw it from `lib/graph.ts`.
-->
<script lang="ts">
  import type { Line } from "emu6502-wasm";
  import { untrack } from "svelte";
  import { stopsAt } from "../lib/breakpoints";
  import { ABOUT_A_LINE, followJump, pressInCode, toggle } from "../lib/code-keys";
  import { draw, type Box, type Wire } from "../lib/graph";
  import { hex4 } from "../lib/hex";
  import { named, targetOf } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import { MOST_BLOCKS, type Page } from "../lib/page.svelte";
  import { rowHeight } from "../lib/rows";
  import Assembly from "./Assembly.svelte";
  import CodeBar from "./CodeBar.svelte";
  import Stop from "./Stop.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 10;
  /** It starts no smaller than this, and people can make it smaller or larger than it starts. */
  const LEAST = 0.6;
  const SIZES = [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.2, 1.5];
  /** The space around it all, in pixels. */
  const AROUND = 16;
  /** In a block: beside the text for a breakpoint and for what ran, on its right, and above and under it. */
  const BESIDE = 26;
  const RIGHT = 12;
  const INSIDE = 5;
  const NARROWEST = 112;
  const WORDS: Record<Wire["kind"], string> = { taken: "yes", notTaken: "no", jump: "", on: "" };

  const id = $props.id();
  let area: HTMLDivElement;
  let bar: CodeBar;
  let width = $state(0);
  let height = $state(0);
  /** What to tell a screen reader after a key press. */
  let said = $state("");

  /** Ten characters on a row, as large as they are on the page. */
  let sample: DOMRectReadOnly | undefined = $state();
  const tall = $derived(sample?.height || rowHeight());
  const wide = $derived((sample?.width || 80) / 10);

  const { routine } = $derived(page);
  /** Where the processor is, looking no more often than anyone could read. */
  const at = $derived.by(() => {
    machine.steady;
    return machine.computer.currentInstruction();
  });
  const chosen = $derived(page.code.line === null ? null : page.subject);

  const nameOf = (address: number) => machine.names.offset(address) || hex4(address);
  /** How much of a comment there is room for. The code shows more. */
  const LONGEST_COMMENT = 30;
  /** What someone wrote about a line, as the graph has it. */
  function commentAt(address: number): string {
    const comment = machine.names.comment(address);
    if (!comment) return "";
    return `  ; ${comment.length > LONGEST_COMMENT ? `${comment.slice(0, LONGEST_COMMENT - 1).trimEnd()}…` : comment}`;
  }
  /** What is at the top of a block: its name, if it has one. The first always says where this is. */
  const titleOf = (start: number) => machine.names.at(start) || (start === routine.start ? hex4(start) : "");

  const texts = $derived(
    new Map(routine.blocks.flatMap(({ lines }) => lines).map((line) => [line.address, { text: named(line, machine.names).text, target: targetOf(line), comment: commentAt(line.address) }])),
  );
  const drawing = $derived(
    draw(routine.blocks, {
      block: ({ start, lines }) => {
        const title = titleOf(start);
        const longest = Math.max(title.length, ...lines.map(({ address }) => texts.get(address)!.text.length + texts.get(address)!.comment.length));
        return {
          width: Math.ceil(Math.max(NARROWEST, BESIDE + longest * wide + RIGHT)),
          height: (lines.length + (title ? 1 : 0)) * tall + 2 * INSIDE,
        };
      },
      out: (address) => ({ width: Math.ceil(nameOf(address).length * wide + 2 * RIGHT), height: tall + 2 * INSIDE }),
    }),
  );

  /** What changes as it runs, for each instruction. */
  const marks = $derived.by(() => {
    machine.steady;
    const { heat } = machine;
    return new Map([...routine.addresses].map((address) => [address, { ...stopsAt(machine, address), ran: heat.fetches[address] }]));
  });
  /** The routine that it is paused in, if that isn't this one. */
  const elsewhere = $derived(machine.running || routine.addresses.has(at) ? null : machine.computer.routineAt(at));

  const fits = $derived(Math.min(1, Math.max(LEAST, Math.min((width - 2 * AROUND) / drawing.width, (height - 2 * AROUND) / drawing.height))));
  const scale = $derived(page.graphSize ?? fits);

  /** The way out that the keyboard is at, if it isn't at a line. Only for as long as it is drawn. */
  let out = $state.raw<Box | null>(null);
  const chosenOut = $derived<Box | null>(out && drawing.boxes.includes(out) ? out : null);

  const boxOf = (address: number | null) =>
    drawing.boxes.find(({ block }) => block?.lines.some((line) => line.address === address));
  const current = $derived(chosenOut ?? boxOf(chosen ?? at) ?? null);

  /** Where the processor can go from a block, for those who can't see the lines. */
  function describeWays(box: Box): string {
    const ways = drawing.wires.filter(({ from }) => from === box).map(({ kind, to }) => {
      const where = `${to.block ? "" : "leaves for "}${nameOf(to.address)}`;
      return WORDS[kind] ? `${WORDS[kind]}: ${where}` : `then ${where}`;
    });
    return ways.length > 0 ? ways.join(", ") : "ends here";
  }

  /** Everything that a box says. */
  const views = $derived(
    drawing.boxes.map((box, index) => {
      const title = box.block ? titleOf(box.address) : nameOf(box.address);
      const lines = (box.block?.lines ?? []).map(({ address }) => {
        const { text, target, comment } = texts.get(address)!;
        return { address, text, target, comment, goes: address === chosen && target !== null, ...marks.get(address)! };
      });
      return { box, index, title, lines, isHere: box.block ? lines.some(({ address }) => address === at) : box.address === elsewhere };
    }),
  );
  const lines = $derived(
    drawing.wires.map((wire) => {
      const [start, end] = [wire.points[0], wire.points.at(-1)!];
      // Its word goes beside where it starts, on the side away from the other.
      const isLeft = drawing.wires.every(({ from, points }) => from !== wire.from || start.x <= points[0].x);
      return { ...wire, start, end, isLeft, path: `M${wire.points.map(({ x, y }) => `${x} ${y}`).join("L")}` };
    }),
  );

  $effect(() => {
    // For whatever runs.
    machine.names;
    machine.running;
    machine.look;
    untrack(() => page.keepUp());
  });

  // Keep what matters in view: the chosen line, or while paused, the next one.
  const wanted = $derived(chosen ?? (machine.running ? null : at));
  let shown: number | null = null;
  $effect(() => {
    void [wanted, scale, width, height, drawing, chosenOut];
    untrack(() => {
      if (shown !== routine.start) {
        shown = routine.start;
        const first = area.querySelector(".box")?.getBoundingClientRect();
        if (first) area.scrollBy(first.left + first.width / 2 - area.getBoundingClientRect().left - width / 2, -area.scrollTop);
      }
      const box = area.querySelector(chosenOut ? `[data-out="${drawing.boxes.indexOf(chosenOut)}"]` : `.box:has([data-line="${wanted}"])`);
      if (!box) return;
      bringIntoView(box);
      // All of it may not fit.
      const line = box.querySelector(`[data-line="${wanted}"]`);
      if (line) bringIntoView(line);
    });
  });

  /** Scroll no further than it takes. */
  function bringIntoView(element: Element) {
    const [its, all] = [element.getBoundingClientRect(), area.getBoundingClientRect()];
    const by = (start: number, end: number, from: number, to: number) => (start < from ? start - from : Math.max(0, Math.min(end - to, start - from)));
    area.scrollBy(
      by(its.left - AROUND / 2, its.right + AROUND / 2, all.left, all.left + area.clientWidth),
      by(its.top - AROUND / 2, its.bottom + AROUND / 2, all.top, all.top + area.clientHeight),
    );
  }

  $effect(() => {
    if (page.wantsFocus !== "graph") return;
    page.wantsFocus = null;
    area.scrollIntoView({ block: "nearest" });
    area.focus({ preventScroll: true });
  });

  /** Draw it a step larger or smaller. */
  function resize(by: 1 | -1) {
    page.graphSize = (by > 0 ? SIZES.find((size) => size > scale + 0.01) : SIZES.findLast((size) => size < scale - 0.01)) ?? scale;
  }

  // Choosing

  function choose(address: number) {
    out = null;
    page.choose(address);
    // For the code, when that shows again.
    page.wanted = address;
  }

  /** Choose a block by its first line or its last, or a way out. */
  function chooseBox(box: Box, line = 0) {
    if (box.block) choose(box.block.lines.at(line)!.address);
    else out = box;
  }

  function leaveFor(address: number) {
    out = null;
    page.goToCode(address);
    said = `Now at ${nameOf(address)}.`;
  }

  function click(event: MouseEvent) {
    const target = event.target as HTMLElement;
    const way = target.closest<HTMLElement>("[data-out]");
    if (way) return leaveFor(drawing.boxes[Number(way.dataset.out)].address);
    const line = target.closest<HTMLElement>("[data-line]");
    if (!line) return;
    if (target.closest(".names")) return void (said = followJump(machine, page));
    const address = Number(line.dataset.line);
    choose(address);
    if (line.matches(".title")) page.about = address;
    if (target.closest(".gutter")) said = toggle(machine, address);
  }

  function point(event: PointerEvent) {
    const target = event.target as HTMLElement;
    const name = target.closest<HTMLElement>("[data-name]");
    const line = target.closest<HTMLElement>("[data-line]");
    page.pointed = name ? Number(name.dataset.name) : null;
    page.over = line ? Number(line.dataset.line) : null;
  }

  /** Where a mouse took hold of the space between the blocks, to move it all. */
  let held: { x: number; y: number } | null = $state(null);

  function takeHold(event: PointerEvent) {
    if (event.pointerType !== "mouse" || event.button !== 0 || (event.target as Element).closest(".box")) return;
    // Not on a scrollbar
    if (event.offsetX > area.clientWidth && event.target === area) return;
    held = { x: event.clientX + area.scrollLeft, y: event.clientY + area.scrollTop };
    area.setPointerCapture(event.pointerId);
  }

  function moveHeld(event: PointerEvent) {
    if (held) area.scrollTo(held.x - event.clientX, held.y - event.clientY);
  }

  // By keyboard

  /** Every block with the ways out of it after it, which is the order that Tab goes in. */
  const order = $derived(
    drawing.boxes.filter(({ block }) => block).flatMap((box) => [
      box,
      ...new Set(drawing.wires.filter(({ from, to }) => from === box && !to.block).map(({ to }) => to)),
    ]),
  );

  const middle = (box: Box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

  /** The nearest to the left or right. What is at about the same height counts as nearer. */
  function beside(box: Box, side: 1 | -1): Box | undefined {
    const from = middle(box);
    const far = (other: Box) => Math.abs(middle(other).x - from.x) + 3 * Math.abs(middle(other).y - from.y);
    const there = drawing.boxes.filter((other) => (middle(other).x - from.x) * side > 1);
    return there.sort((one, other) => far(one) - far(other))[0];
  }

  /** A line down or up, and at the end of a block, on to the one that comes after or before. */
  function goLine(box: Box, by: 1 | -1) {
    const lines: Line[] = box.block?.lines ?? [];
    const next = lines[lines.findIndex(({ address }) => address === chosen) + by];
    if (!chosenOut && next) return choose(next.address);
    if (by > 0) {
      // After a branch, that is where it goes on if it doesn't jump.
      const way = drawing.wires.findLast(({ from }) => from === box);
      if (way) chooseBox(way.to);
      return;
    }
    const ways = drawing.wires.filter(({ from, to }) => to === box && from.y < box.y);
    const nearest = ways.sort((one, other) => other.from.y - one.from.y)[0];
    if (nearest) chooseBox(nearest.from, -1);
  }

  function goAmong(key: string): void {
    const box = current ?? drawing.boxes[0];
    if (!box) return;
    // From nothing chosen, start where the processor is, or at the top.
    if (!chosenOut && chosen === null) return routine.addresses.has(at) ? choose(at) : chooseBox(drawing.boxes[0]);
    if (key === "ArrowUp" || key === "ArrowDown") return goLine(box, key === "ArrowUp" ? -1 : 1);
    const next = beside(box, key === "ArrowLeft" ? -1 : 1);
    if (next) chooseBox(next);
  }

  function keyDown(event: KeyboardEvent) {
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    const key = event.key.toLowerCase();
    if (plain && event.key === "Tab") {
      // Until something is chosen, Tab goes past all of it, and at the end it goes on.
      if (!chosenOut && chosen === null) return;
      const next = order[order.indexOf(current!) + (event.shiftKey ? -1 : 1)];
      if (!next) return;
      chooseBox(next);
    } else if (plain && /^Arrow/.test(event.key)) goAmong(event.key);
    else if (plain && event.key === "Home" && order.length > 0) chooseBox(order[0]);
    else if (plain && event.key === "End" && order.length > 0) chooseBox(order.at(-1)!);
    else if (plain && key === "g") bar.goTo();
    else if (plain && chosenOut && key === "enter") leaveFor(chosenOut.address);
    else if (plain && chosenOut && ABOUT_A_LINE.includes(key)) said = "That is another routine. Enter goes there.";
    else {
      const done = pressInCode(machine, page, event, true);
      if (done === null) return;
      said = done;
    }
    event.preventDefault();
  }

  const activeId = $derived(
    chosenOut ? `${id}-out-${drawing.boxes.indexOf(chosenOut)}` : chosen !== null && routine.addresses.has(chosen) ? `${id}-${chosen}` : undefined,
  );
</script>

<section class="panel" aria-label="Graph">
  <CodeBar bind:this={bar} {machine} {page} title="Graph" about="debugger/graph" label="Go to a routine, by name or address" bind:said>
    <div class="sizes" role="group" aria-label="Size of the graph">
      <button class="small" aria-label="Smaller" title="Smaller" aria-disabled={scale <= SIZES[0]} onclick={() => resize(-1)}>−</button>
      <button class="small" aria-pressed={page.graphSize === null} onclick={() => (page.graphSize = null)}>Fit</button>
      <button class="small" aria-label="Larger" title="Larger" aria-disabled={scale >= SIZES.at(-1)!} onclick={() => resize(1)}>+</button>
    </div>
  </CodeBar>
  <p class="unseen" role="status">{said}</p>
  <div class="sample" aria-hidden="true" bind:contentRect={sample}>0123456789</div>
  <div class="around">
    <div
      class={["rows", { held }]}
      style:--rows={FEWEST}
      bind:this={area}
      bind:offsetWidth={width}
      bind:offsetHeight={height}
      role="listbox"
      tabindex="0"
      aria-label="{nameOf(routine.start)} as blocks. Arrow keys choose a line, Tab goes from block to block, Enter goes to the address it names, Space shows the code. The Keys button lists more."
      aria-activedescendant={activeId}
      onclick={click}
      onkeydown={keyDown}
      onpointerover={point}
      onpointerleave={() => (page.pointed = page.over = null)}
      onpointerdown={takeHold}
      onpointermove={moveHeld}
      onlostpointercapture={() => (held = null)}
    >
      {#if drawing.boxes.length > 0}
        <div class="room" style:width="{drawing.width * scale + 2 * AROUND}px" style:height="{drawing.height * scale + 2 * AROUND}px" role="presentation">
          <div class="drawing" style:width="{drawing.width}px" style:height="{drawing.height}px" style:transform="scale({scale})" role="presentation">
            <svg width={drawing.width} height={drawing.height} aria-hidden="true">
              {#each lines as { kind, from, path, start, end, isLeft }, index (index)}
                <g class={[kind, { strong: from === current }]}>
                  <path d={path} />
                  <path class="head" d="M{end.x} {end.y}l-4.5 -7h9z" />
                  {#if WORDS[kind]}
                    <text x={start.x + (isLeft ? -5 : 5)} y={start.y + 13} text-anchor={isLeft ? "end" : "start"}>{WORDS[kind]}</text>
                  {/if}
                </g>
              {/each}
            </svg>
            {#each views as { box, index, title, lines, isHere } (index)}
              {#if box.block}
                <div
                  class={["box", { here: isHere, chosen: box === current && chosen !== null }]}
                  style:left="{box.x}px" style:top="{box.y}px" style:width="{box.width}px" style:height="{box.height}px"
                  style:padding="{INSIDE - 1}px 0"
                  role="group"
                  aria-label="Block {index + 1} of {routine.blocks.length}{title ? `, ${title}` : ''}; {describeWays(box)}"
                >
                  {#if title}
                    <div class="line title" data-line={box.address} aria-hidden="true">
                      <span class={{ marked: page.isMarked(box.address) }} data-name={box.address} data-explain="name" data-called={title}>{title}</span>
                    </div>
                  {/if}
                  {#each lines as { address, text, target, comment, goes, stop, ran } (address)}
                    <div
                      class={["line", { now: address === at, over: page.over === address }]}
                      role="option"
                      id="{id}-{address}"
                      aria-selected={!chosenOut && address === chosen}
                      aria-current={address === at || undefined}
                      data-line={address}
                    >
                      <Stop {stop} />
                      <span class="ran" style:opacity={ran}></span>
                      <span class={["text", { names: goes }]}><Assembly {text} {target} marked={page.isMarked(target)} does={goes ? "Click to go there" : undefined} /></span>
                      {#if comment}<span class="comment" title={machine.names.comment(address)}>{comment}</span>{/if}
                    </div>
                  {/each}
                </div>
              {:else}
                <div
                  class={["box", "out", { here: isHere }]}
                  style:left="{box.x}px" style:top="{box.y}px" style:width="{box.width}px" style:height="{box.height}px"
                  role="option"
                  id="{id}-out-{index}"
                  aria-selected={box === chosenOut}
                  aria-current={isHere || undefined}
                  aria-label="Leaves for {title}"
                  data-out={index}
                  data-explain="debugger/way-out"
                  data-does="Click to go there"
                >{title}</div>
              {/if}
            {/each}
          </div>
        </div>
      {:else}
        <p class="none">Nothing that was found gets to {hex4(routine.start)}, so it is probably data. Choose a routine, or press Follow to see the one that runs.</p>
      {/if}
    </div>
    {#if routine.blocks.length === MOST_BLOCKS}
      <p class="cut">These are the {MOST_BLOCKS} blocks nearest to its start. It goes on.</p>
    {/if}
  </div>
</section>

<style>
  .panel {
    --side: 0px;
    container-type: inline-size;
    padding-right: 0;
    padding-left: 0;
  }

  .sample {
    position: absolute;
    visibility: hidden;
    /* As titles are. Nothing else is wider. */
    font-weight: 600;
    height: var(--row);
    font-family: var(--mono);
    font-size: var(--small);
    line-height: var(--row);
  }

  .around {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .rows {
    overflow: auto;
    overscroll-behavior: contain;
    background: var(--sunken);
    font-family: var(--mono);
    cursor: grab;
  }

  .rows.held {
    cursor: grabbing;
    user-select: none;
  }

  .rows:focus-visible {
    outline-offset: -3px;
  }

  .room {
    position: relative;
    margin: 0 auto;
    padding: 16px;
  }

  .drawing {
    position: relative;
    transform-origin: 0 0;
  }

  svg {
    position: absolute;
    overflow: visible;
  }

  path {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
  }

  .head,
  text {
    fill: currentColor;
    stroke: none;
  }

  text {
    font: 600 11px var(--sans);
  }

  .on,
  .jump {
    color: var(--muted);
  }

  .taken {
    color: var(--ran);
  }

  .notTaken {
    color: var(--written);
  }

  .strong path:not(.head) {
    stroke-width: 3;
  }

  .box {
    position: absolute;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface);
    cursor: default;
  }

  .here {
    border-color: var(--accent);
  }

  .chosen,
  .out[aria-selected="true"] {
    outline: 2px solid var(--muted);
  }

  .line {
    display: grid;
    grid-template-columns: 1rem 0.1875rem auto 1fr;
    gap: 0 0.25rem;
    height: var(--row);
    line-height: var(--row);
    white-space: pre;
  }

  .line :global(.gutter) {
    margin: 0;
  }

  .title {
    display: block;
    padding-left: 26px;
    color: var(--ran);
    font-weight: 600;
  }

  .comment {
    white-space: pre;
    opacity: 0.8;
  }

  .ran {
    margin: 2px 0;
    border-radius: 2px;
    background: var(--ran);
  }

  .now,
  .out.here {
    background: color-mix(in srgb, var(--accent) 16%, var(--surface));
    font-weight: 600;
  }

  .line[aria-selected="true"] {
    box-shadow: inset 0 0 0 1px var(--muted);
  }

  .names {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
    cursor: pointer;
  }

  .out {
    display: grid;
    place-items: center;
    border: 1px dashed var(--muted);
    color: var(--ran);
    font-weight: 600;
    white-space: pre;
    cursor: pointer;
  }

  .out:hover {
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }

  .none {
    max-width: 30rem;
    padding: 1rem 1.125rem;
    color: var(--muted);
    font-family: var(--sans);
  }

  .sizes {
    display: flex;
  }

  .sizes button {
    min-width: 2rem;
    padding: 0 0.5rem;
    border-radius: 0;
  }

  .sizes button:first-child {
    border-radius: 7px 0 0 7px;
  }

  .sizes button:last-child {
    border-radius: 0 7px 7px 0;
  }

  .sizes button + button {
    margin-left: -1px;
  }

  @media (any-pointer: coarse) {
    .sizes button {
      min-width: 2.75rem;
    }
  }

  .cut {
    padding: 0.25rem 0.75rem;
    border-top: 1px solid var(--line);
    color: var(--muted);
    font-size: var(--small);
  }
</style>
