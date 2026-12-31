<script lang="ts">
  import { onDestroy } from "svelte";
  import { between, givesOf, leastOf, namesOf, pushed, type Span } from "../lib/arrange";
  import { dragsNotFlicks } from "../lib/finger";
  import type { Page } from "../lib/page.svelte";
  import { cardsOf, type Card, type Group, type Part } from "../lib/views";

  interface Props {
    page: Page;
    group: Group;
    /** Which one: 0 is after the first part of the group. */
    index: number;
    /** How high a card is that fits its contents, in rems. */
    fits: (card: Card) => number;
  }

  let { page, group, index, fits }: Props = $props();

  /** How far an arrow key goes, and Page Up or Page Down, in rems. */
  const STEP = 1;
  const LEAP = 5;

  let line: HTMLDivElement | undefined = $state();
  let dragging = $state(false);
  /** Stop following the mouse, if a drag is going on. */
  let letGo = () => {};
  onDestroy(() => letGo());

  const isAcross = $derived(group.way === "across");
  const gives = $derived(group.parts.map(givesOf));
  const pair = $derived(between(gives, index));
  /** Whether the one before this changes the same two panes. Then the keyboard needs only that. */
  const isRepeat = $derived(index > 0 && String(between(gives, index - 1)) === String(pair));

  const names = $derived(pair?.map((at) => namesOf(cardsOf(group.parts[at]).map((card) => page.tab(card)))) ?? []);
  const share = $derived.by(() => {
    const [one, other] = pair?.map((at) => group.parts[at].grow) ?? [];
    return one && other ? Math.round((one / (one + other)) * 100) : null;
  });

  const rem = () => parseFloat(getComputedStyle(document.documentElement).fontSize);

  /** The parts of the group as they are on the page, in pixels. */
  function measure(): Span[] {
    const boxes = [...line!.parentElement!.children].filter((child): child is HTMLElement => child instanceof HTMLElement && "part" in child.dataset);
    return group.parts.map((part, at) => {
      const { width, height } = boxes[at].getBoundingClientRect();
      return { size: isAcross ? width : height, least: (part.grow === undefined ? 2 : leastOf(part, group.way, fits)) * rem(), gives: gives[at] };
    });
  }

  /** Move it by so many pixels from where the panes were then. */
  function move(spans: Span[], by: number, keep: boolean) {
    const sizes = pushed(spans, index, by);
    const shared = spans.flatMap(({ gives }, at) => (gives === "share" ? [at] : []));
    const room = shared.reduce((sum, at) => sum + sizes[at], 0);
    const shares = shared.reduce((sum, at) => sum + group.parts[at].grow!, 0);
    const next = group.parts.flatMap((part: Part, at): [string, { grow: number } | { height: number }][] => {
      if (gives[at] === "share") return [[part.id!, { grow: (sizes[at] / room) * shares }]];
      return gives[at] === "fit" && sizes[at] !== spans[at].size ? [[part.id!, { height: sizes[at] / rem() }]] : [];
    });
    page.resize(group.id!, Object.fromEntries(next), keep);
  }

  function pointerDown(event: PointerEvent) {
    if (event.button !== 0 || !pair) return;
    event.preventDefault();
    dragsNotFlicks(line!);
    line!.focus({ preventScroll: true });
    line!.setPointerCapture(event.pointerId);
    const before = page.arrangement;
    const spans = measure();
    const start = isAcross ? event.clientX : event.clientY;
    const at = (event: PointerEvent) => (isAcross ? event.clientX : event.clientY) - start;
    let by = 0;
    let hasMoved = false;
    dragging = true;
    const drag = (event: PointerEvent) => {
      hasMoved = true;
      move(spans, (by = at(event)), false);
    };
    const end = (event: Event) => {
      if (event instanceof KeyboardEvent) {
        if (event.key !== "Escape") return;
        event.preventDefault();
        event.stopPropagation();
        by = 0;
      }
      letGo();
      if (by !== 0) move(spans, by, true);
      else if (hasMoved) page.restore(before);
    };
    const ENDS = ["pointerup", "pointercancel", "keydown"] as const;
    letGo = () => {
      window.removeEventListener("pointermove", drag);
      for (const name of ENDS) window.removeEventListener(name, end, true);
      dragging = false;
      letGo = () => {};
    };
    window.addEventListener("pointermove", drag);
    for (const name of ENDS) window.addEventListener(name, end, true);
  }

  function keyDown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const steps: Record<string, number> = {
      [isAcross ? "ArrowLeft" : "ArrowUp"]: -STEP,
      [isAcross ? "ArrowRight" : "ArrowDown"]: STEP,
      PageUp: -LEAP,
      PageDown: LEAP,
      Home: -Infinity,
      End: Infinity,
    };
    if (event.key === "Enter") page.evenOut(group.id!, index);
    else if (event.key in steps) {
      const spans = measure();
      const all = spans.reduce((sum, { size }) => sum + size, 0);
      move(spans, Math.max(-all, Math.min(all, steps[event.key] * rem())), true);
    } else return;
    event.preventDefault();
  }
</script>

{#if !pair}
  <div class={["line", group.way]}></div>
{:else if isRepeat}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div bind:this={line} class={["line", "moves", group.way, { dragging }]} aria-hidden="true"
    onpointerdown={pointerDown} ondblclick={() => page.evenOut(group.id!, index)}></div>
{:else}
  <!-- A separator that can move is a control, which Svelte doesn't know. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={line}
    class={["line", "moves", group.way, { dragging }]}
    role="separator"
    tabindex="0"
    aria-orientation={isAcross ? "vertical" : "horizontal"}
    aria-label="Between {names[0]} and {names[1]}"
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={share ?? 50}
    aria-valuetext={share === null ? undefined : `${share}% and ${100 - share}%`}
    onpointerdown={pointerDown}
    ondblclick={() => page.evenOut(group.id!, index)}
    onkeydown={keyDown}
  ></div>
{/if}

<style>
  .line {
    position: relative;
    z-index: 1;
    flex: 0 0 1px;
    background: var(--line);
  }

  /* Easier to hit than it is to see. */
  .moves::after {
    --reach: 3px;
    position: absolute;
    inset: 0 calc(-1 * var(--reach));
    content: "";
  }

  .moves.down::after {
    inset: calc(-1 * var(--reach)) 0;
  }

  .moves {
    touch-action: none;
  }

  .moves.across {
    cursor: col-resize;
  }

  .moves.down {
    cursor: row-resize;
  }

  .moves:hover::after,
  .dragging::after {
    background: color-mix(in srgb, var(--accent) 45%, transparent);
  }

  .moves:focus-visible {
    outline: 0;
  }

  .moves:focus-visible::after {
    --reach: 1px;
    background: var(--accent);
  }

  @media (any-pointer: coarse) {
    .moves::after {
      --reach: 9px;
    }

    .moves:hover:not(.dragging)::after {
      background: none;
    }
  }
</style>
