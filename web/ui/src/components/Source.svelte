<script lang="ts">
  import { tick, untrack } from "svelte";
  import { stopsOf } from "../lib/breakpoints";
  import { ABOUT_A_LINE, followJump, pressInCode, toggle } from "../lib/code-keys";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { rowHeight } from "../lib/rows";
  import { aboutWords, placeAt, type SourcePlace, wordsIn } from "../lib/source";
  import GoTo from "./GoTo.svelte";
  import Stop from "./Stop.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const FEWEST = 10;
  /** How many bytes to list of those that have changed. */
  const MOST_CHANGED = 3;
  const NOTHING = "Nothing in this file from here on is code or data.";
  const id = $props.id();
  let list: HTMLDivElement | undefined = $state();
  let goTo: GoTo;
  let height = $state(FEWEST * rowHeight());
  /** Whether a mouse is over the list. It stays still then, to be clicked. */
  let pointing = $state(false);
  /** What to tell a screen reader after a key press. */
  let said = $state("");

  const { source } = $derived(page);
  const file = $derived(source?.files[page.reading.file]);
  const count = $derived(file?.lines.length ?? 0);

  let sample: DOMRectReadOnly | undefined = $state();
  const tall = $derived(sample?.height || rowHeight());
  const down = $derived(Math.max(1, Math.floor(height / tall)));
  const lowest = $derived(Math.max(0, count * tall - height));
  const scrolled = $derived(Math.min(Math.max(page.reading.first * tall + page.reading.above, 0), lowest));
  const first = $derived(Math.floor(scrolled / tall));

  /** The instruction the processor is at, looking no more often than anyone could read. */
  const at = $derived.by(() => {
    machine.steady;
    return machine.computer.currentInstruction();
  });
  /** The line that made it. */
  const now = $derived.by(() => {
    machine.steady;
    return source && machine.asItRuns(() => page.lineOf(at));
  });
  const chosen = $derived(source && page.sourceLine);
  /** The one to keep in view. */
  const wanted = $derived(chosen ?? (page.code.following ? now : null));
  const overLine = $derived(source && page.over !== null ? page.lineOf(page.over) : null);

  const isAt = (place: SourcePlace | null, line: number) => place?.file === page.reading.file && place.line === line;

  const rows = $derived.by(() => {
    machine.steady;
    if (!source || !file) return [];
    const { computer, names, breakpoints } = machine;
    return file.lines.slice(first, first + down + 2).map((text, index) => {
      const line = first + index + 1;
      const places = source.madeBy({ file: page.reading.file, line }).map((span) => ({ ...span, ...placeAt(machine, span.first) }));
      const here = breakpoints.filter((it) =>
        it.when === "run" && places.some(({ address, bank, size }) => {
          const its = bank ?? computer.bankAt(address) ?? null;
          return it.first < address + size && address <= it.last && (it.bank ?? its) === its;
        }),
      );
      const shown = places.find(({ bank }) => bank === null);
      const memory = shown && computer.peekRange(shown.address, shown.size);
      const isChanged = shown && memory!.some((byte, at) => byte !== names.program[shown.first + at]);
      const words = wordsIn(text).map((word) => {
        // A name counts only where it is written the same, as constants can look much like one.
        const address = (word.kind === "name" || word.kind === "label") && word.text.length > 1 ? names.find(word.text) : null;
        return address !== null && names.has(word.text)
          ? { ...word, address, kind: names.isRoutine(address) ? ("routine" as const) : ("variable" as const) }
          : { ...word, address: null };
      });
      // What the code says about it, as the source can't be changed.
      const own = shown && names.isOwn(shown.address) ? `called ${names.at(shown.address)}` : "";
      const comment = shown ? names.comment(shown.address) : "";
      const made = shown ? computer.disassemble(shown.address, 1)[0].text.replace("*", "").slice(0, 3) : "";
      const about = aboutWords(words, made);
      return {
        line,
        words: words.map((word, index) => ({ ...word, about: about[index], at: word.address ?? shown?.address })),
        stop: stopsOf(here),
        stopsAt: here.find((it) => it.first === it.last)?.first,
        yours: [own, comment].filter(Boolean).join(": "),
        changed: isChanged ? `${Array.from(memory!.subarray(0, MOST_CHANGED), hex2).join(" ")}${memory!.length > MOST_CHANGED ? " …" : ""}` : "",
      };
    });
  });

  const note = $derived.by(() => {
    if (!source) return page.sourceFailed ? "It couldn't be fetched." : "Fetching it…";
    if (wanted || machine.running) return "";
    if (!page.code.following) return page.code.line === null ? "" : `No line made what is at ${hex4(page.code.line)}.`;
    const { computer, names } = machine;
    return `The processor is outside it, in ${names.whereIs(at, computer.regions()) || hex4(at)}.`;
  });
  const isLost = $derived(wanted !== null && (wanted.file !== page.reading.file || !fits(wanted.line)));

  $effect(() => {
    // For whatever runs.
    machine.program;
    machine.names;
    machine.running;
    machine.look;
    untrack(() => {
      page.keepUp();
      if (!page.sourceFailed) void page.fetchSource();
    });
  });

  // Keep in step with the code, unless a mouse is about to click something. Only when the line
  // changes, so that someone can look around in the meantime.
  const step = $derived(wanted && `${wanted.file}:${wanted.line}`);
  let shown: string | null = null;
  $effect(() => {
    if (step === shown || (step && pointing && machine.running)) return;
    shown = step;
    if (step) untrack(() => bringIntoView(wanted!));
  });

  // Move the list itself to where it should be.
  $effect(() => {
    if (!list || Math.abs(list.scrollTop - scrolled) < 1) return;
    // Another file is not on the page yet, and the list would stop where this one ends.
    void tick().then(() => {
      if (list) list.scrollTop = scrolled;
    });
  });

  $effect(() => {
    if (page.wantsFocus !== "code" || !list) return;
    page.wantsFocus = null;
    list.scrollIntoView({ block: "nearest" });
    list.focus({ preventScroll: true });
  });

  function onscroll() {
    if (!list || Math.abs(list.scrollTop - scrolled) < 1) return;
    const line = Math.floor(list.scrollTop / tall);
    lookAt({ ...page.reading, first: line, above: list.scrollTop - line * tall });
  }

  /** Someone moved it themselves, so stay there and don't follow the processor. */
  function lookAt(place: typeof page.reading) {
    page.reading = place;
    if (page.code.following) page.code = { ...page.code, following: false };
  }

  /** Whether all of a line can be seen, not off by less than a pixel. */
  function fits(line: number): boolean {
    return 0.5 + (line - 1) * tall >= scrolled && line * tall <= scrolled + height + 0.5;
  }

  /** If a line isn't in view, put it a third of the way down. */
  function bringIntoView({ file, line }: SourcePlace) {
    if (file === page.reading.file && fits(line)) return;
    page.reading = { file, first: Math.max(0, line - 1 - Math.floor(down / 3)), above: 0 };
  }

  /** Choose a line, scrolling no further than it takes. */
  function choose(line: number) {
    const to = Math.min(Math.max(line, 1), count);
    const { file } = page.reading;
    if (!fits(to)) page.reading = { file, first: to <= first + 1 ? to - 1 : to - down, above: 0 };
    page.chooseSource({ file, line: to });
  }

  function click(event: MouseEvent) {
    const target = event.target as HTMLElement;
    const row = target.closest<HTMLElement>("[data-line]");
    if (!row) return;
    const line = Number(row.dataset.line);
    page.chooseSource({ file: page.reading.file, line });
    const name = target.closest<HTMLElement>("[data-name]");
    if (name) page.about = Number(name.dataset.name);
    if (!target.closest(".gutter")) return;
    const address = rows.find((it) => it.line === line)?.stopsAt ?? page.subject;
    said = page.madeNothing || address === null ? NOTHING : toggle(machine, address);
  }

  function point(event: PointerEvent) {
    const target = event.target as HTMLElement;
    const name = target.closest<HTMLElement>("[data-name]");
    page.pointed = name ? Number(name.dataset.name) : null;
    const line = Number(target.closest<HTMLElement>("[data-line]")?.dataset.line);
    const [made] = line ? source!.madeBy({ file: page.reading.file, line }) : [];
    const place = made && placeAt(machine, made.first);
    page.over = place && place.bank === null ? place.address : null;
  }

  function leave() {
    pointing = false;
    page.pointed = page.over = null;
  }

  /** Go to what the name in a line stands for. */
  function follow(event: MouseEvent) {
    if ((event.target as HTMLElement).closest("[data-name]")) said = page.madeNothing ? NOTHING : followJump(machine, page);
  }

  function keyDown(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowUp: -1, ArrowDown: 1, PageUp: -down, PageDown: down };
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    const from = chosen?.file === page.reading.file ? chosen.line : null;
    if (plain && event.key in steps) choose(from !== null ? from + steps[event.key] : isAt(now, now?.line ?? 0) ? now!.line : first + 1);
    else if (plain && event.key === "Home") choose(1);
    else if (plain && event.key === "End") choose(count);
    else if (plain && event.key.toLowerCase() === "g") goTo.focus();
    else if (plain && page.madeNothing && ABOUT_A_LINE.includes(event.key.toLowerCase())) said = NOTHING;
    else {
      const done = pressInCode(machine, page, event);
      if (done === null) return;
      said = done;
    }
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Source">
  <div class="heading">
    <h2 data-explain="debugger/source">Source</h2>
    {#if source}
      <select
        class="small"
        aria-label="File"
        value={page.reading.file}
        onchange={(event) => lookAt({ file: Number(event.currentTarget.value), first: 0, above: 0 })}
      >
        {#each source.files as { name, path }, index (path)}<option value={index}>{name}</option>{/each}
      </select>
    {/if}
    <GoTo bind:this={goTo} {machine} label="Go to a line of source, by name or address"
      onplace={(address, bank) => {
        page.goToCode(address, bank);
        if (page.lineOf(address)) list?.focus({ preventScroll: true });
        else page.wantsFocus = "code";
      }} />
  </div>
  <p class="unseen" role="status">{said}</p>
  <div class="sample" aria-hidden="true" bind:contentRect={sample}></div>
  <div class="body">
    {#if note || isLost}
      <div class="note">
        {#if isLost}
          <span>The code is at line {wanted!.line} of {source!.files[wanted!.file].name}.</span>
          <button class="small" onclick={() => bringIntoView(wanted!)}>Show it</button>
        {:else}
          <span>{note}</span>
          {#if page.sourceFailed}<button class="small" onclick={() => page.fetchSource()}>Try again</button>{/if}
        {/if}
      </div>
    {/if}
    <div
      class="rows"
      style:--rows={FEWEST}
      bind:this={list}
      bind:clientHeight={height}
      {onscroll}
      role="listbox"
      tabindex="0"
      aria-label="{file?.name ?? 'Source'}. Arrow keys choose a line, Enter goes to the address it names, B makes it pause there. The Keys button lists more."
      aria-activedescendant={rows.some(({ line }) => isAt(chosen, line)) ? `${id}-${chosen!.line}` : undefined}
      onclick={click}
      ondblclick={follow}
      onkeydown={keyDown}
      onpointerover={point}
      onpointerenter={(event) => (pointing = event.pointerType === "mouse")}
      onpointerleave={leave}
    >
      <div class="whole" style:height="{count * tall}px" style:padding-top="{first * tall}px" role="presentation">
        {#each rows as { line, words, stop, changed, yours } (line)}
          <div
            class={["line", { now: isAt(now, line), over: isAt(overLine, line) }]}
            role="option"
            id="{id}-{line}"
            aria-selected={isAt(chosen, line)}
            aria-current={isAt(now, line) || undefined}
            aria-setsize={count}
            aria-posinset={line}
            data-line={line}
          >
            <Stop {stop} />
            <span class="number">{line}</span>
            <!-- On one line, as spaces show. -->
            <span class="text">{#each words as { text, kind, address, about, at }, index (index)}{#if address !== null}<span class={[kind, { marked: page.isMarked(address) }]} data-name={address} data-explain={about} data-at={at} data-called={text}>{text}</span>{:else if about}<span class={kind} data-explain={about} data-at={about === "instruction" || about === "operand" ? at : undefined}>{text}</span>{:else}<span class={kind}>{text}</span>{/if}{/each}{#if changed}<span class="changed" data-explain="debugger/changed">now {changed}</span>{/if}{#if yours}<span class="yours" title={yours} data-explain="debugger/notes">{yours}</span>{/if}</span>
          </div>
        {/each}
      </div>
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
    align-items: center;
    justify-content: start;
    gap: 0.375rem;
    padding: 0 0.75rem 0 1.125rem;
  }

  .heading > :global(form) {
    flex: 1 1 7.5rem;
    max-width: 14rem;
  }

  .heading :global(input) {
    flex-basis: 4rem;
    width: 4rem;
  }

  select {
    flex: 1 1 6.5rem;
    max-width: 9rem;
    font-family: var(--mono);
  }

  .body {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  /* Over the last line, so that nothing moves when it comes and goes. */
  .note {
    position: absolute;
    z-index: 1;
    right: 0;
    bottom: 0;
    left: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    min-height: 2rem;
    padding: 0.1875rem 0.75rem;
    border-top: 1px solid var(--line);
    background: var(--bar);
    color: var(--muted);
    font-size: var(--small);
  }

  .rows {
    overflow: auto scroll;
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
    width: max-content;
    min-width: 100%;
  }

  .line {
    display: grid;
    grid-template-columns: 1.375rem 4ch max-content;
    gap: 0 0.75rem;
    height: var(--row);
    padding-right: 0.75rem;
    line-height: var(--row);
    white-space: pre;
    cursor: default;
  }

  .number {
    color: var(--muted);
    text-align: right;
  }

  .comment {
    color: var(--muted);
  }

  .text .text,
  .text .number {
    color: var(--read);
  }

  .flow {
    color: var(--written);
  }

  .routine {
    color: var(--ran);
    font-weight: 600;
  }

  .label {
    font-weight: 600;
  }

  .variable {
    color: var(--variable);
  }

  .changed {
    margin-left: 2ch;
    padding: 0 0.3em;
    border-radius: 4px;
    background: var(--lit);
  }

  .yours {
    margin-left: 2ch;
    padding: 0 0.3em;
    border-radius: 4px;
    background: var(--sunken);
  }

  .now {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .line[aria-selected="true"] {
    box-shadow: inset 0 0 0 1px var(--muted);
  }
</style>
