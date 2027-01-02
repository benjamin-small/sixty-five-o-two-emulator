<!--
  The panes of a window: rows and columns that people can resize, fold and move. What goes
  where is all in `lib/arrange.ts`. This draws it, and turns the mouse and the keys into changes.
-->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { canShare, FOLDED, givesOf, isFolded, leastOf, namesOf, zoneAt, type Moved, type Place } from "../lib/arrange";
  import { dragsNotFlicks } from "../lib/finger";
  import type { Shown } from "../lib/panels";
  import type { Page } from "../lib/page.svelte";
  import { ABOUT, cardsOf, isGroup, type Card, type Group, type PanelName, type Part } from "../lib/views";
  import Boundary from "./Boundary.svelte";
  import PaneMenu from "./PaneMenu.svelte";
  import Tabs from "./Tabs.svelte";

  interface Props {
    machine: Shown;
    page: Page;
    /** Draws a panel. */
    panel: Snippet<[PanelName]>;
  }

  let { machine, page, panel }: Props = $props();

  const body = $derived(page.layout.body);
  const cards = $derived(cardsOf(body));

  let area: HTMLDivElement;
  let menu: PaneMenu;

  /** The heights of cards that fit their contents, in rems, and the least a screen can have. */
  const heights: Record<string, number> = $state({});
  const fits = (card: Card) => heights[card.id!] ?? 0;
  /** The least height of the picture itself. `Screen.svelte` has the same. */
  const PICTURE = 7;

  const watch = (card: Card) => (box: HTMLElement) => {
    const under = box.querySelector<HTMLElement>(".fit > .below");
    const measured = under ?? box;
    const observer = new ResizeObserver(() => {
      heights[card.id!] = measured.offsetHeight / parseFloat(getComputedStyle(document.documentElement).fontSize) + (under ? PICTURE : 0);
    });
    observer.observe(measured);
    return () => observer.disconnect();
  };

  /** Mark what is left of a folded pane while its tabs don't all fit, for fingers. */
  const markLong = (strip: HTMLElement) => {
    const observer = new ResizeObserver(() => {
      strip.toggleAttribute("data-long", strip.scrollWidth > strip.clientWidth + 1 || strip.scrollHeight > strip.clientHeight + 1);
    });
    observer.observe(strip);
    return () => observer.disconnect();
  };

  /** Take the keyboard to a panel's tab, or else to its pane's button or title. */
  async function goTo(name: PanelName) {
    await tick();
    const card = cards.find(({ panels }) => panels.includes(name));
    const box = card && area.querySelector(`[data-card="${card.id}"]`);
    const at = box?.querySelector<HTMLElement>(`[data-tab="${name}"]`) ?? box?.querySelector<HTMLElement>("[data-grip]");
    at?.focus({ preventScroll: true });
  }

  function open(card: Card, name: PanelName) {
    page.fold(card, false);
    page.openTab(card, name);
    goTo(name);
  }

  // Dragging a pane or a tab

  /** How far the mouse goes, in pixels, before a press is a drag. */
  const FAR = 5;
  /** How near to the edge of them all means beside them all. */
  const RIM = 12;
  /** The same at the top, where the tabs begin. So a little above it counts too. */
  const TOP = 4;

  interface Drag {
    place: Place | null;
    /** Where it would go, to draw. */
    left: number;
    top: number;
    width: number;
    height: number;
  }

  let drag: Drag | null = $state(null);
  /** Letting go after a drag can count as a click, which this is for ignoring. */
  let justDragged = false;
  /** Whether a button or a finger is down, and what to do once it isn't. */
  let isDown = false;
  let onceUp: (() => void) | null = null;

  function lifted() {
    // Someone who dragged after all wanted that, not a menu.
    if (onceUp && !drag) setTimeout(onceUp);
    onceUp = null;
    isDown = false;
  }

  function pressed(event: PointerEvent) {
    justDragged = false;
    isDown = true;
    if (event.button !== 0 || page.filling) return;
    const at = event.target as Element;
    const box = at.closest<HTMLElement>("[data-card]");
    const card = cards.find(({ id }) => id === box?.dataset.card);
    if (!card) return;
    const tab = at.closest<HTMLElement>("[data-tab]");
    // On a title, but not on something in it that has a use of its own.
    const isTitle = at.closest("[data-grip]") || (at.closest(".heading, .tabs") && !at.closest("button, input, select, a"));
    if (!tab && !isTitle) return;
    dragsNotFlicks(at);
    const what: Moved = tab && card.panels.length > 1 ? { panel: tab.dataset.tab as PanelName } : { card: card.id! };
    const name = "panel" in what ? what.panel : page.tab(card);
    const [x, y] = [event.clientX, event.clientY];

    const move = (event: PointerEvent) => {
      if (event.pointerId !== pointer) return;
      if (!drag && Math.hypot(event.clientX - x, event.clientY - y) < FAR) return;
      drag = aim(what, event.clientX, event.clientY);
    };
    const end = (event: Event) => {
      if (event instanceof PointerEvent && event.pointerId !== pointer) return;
      if (event instanceof KeyboardEvent) {
        if (event.key !== "Escape" || !drag) return;
        event.preventDefault();
        event.stopPropagation();
      }
      window.removeEventListener("pointermove", move);
      for (const name of ENDS) window.removeEventListener(name, end, true);
      if (drag) {
        justDragged = true;
        // The click comes straight after letting go, if it comes at all.
        const forget = () => setTimeout(() => (justDragged = false));
        if (event.type === "keydown") window.addEventListener("pointerup", forget, { capture: true, once: true });
        else forget();
      }
      const place = event.type === "pointerup" ? drag?.place : null;
      drag = null;
      if (!place) return;
      page.move(what, place);
      goTo(name);
    };
    const pointer = event.pointerId;
    const ENDS = ["pointerup", "pointercancel", "keydown"] as const;
    window.addEventListener("pointermove", move);
    for (const name of ENDS) window.addEventListener(name, end, true);
  }

  /** What letting go there would do. */
  function aim(what: Moved, x: number, y: number): Drag {
    const all = area.getBoundingClientRect();
    const boxOf = ({ left, top, width, height }: DOMRect) => ({ left, top, width, height });
    const nowhere = { place: null, left: 0, top: 0, width: 0, height: 0 };
    if (x < all.left || x > all.right || y < all.top - RIM || y > all.bottom) return nowhere;
    const half = ({ left, top, width, height }: DOMRect, side: "left" | "right" | "above" | "below", share: number) => ({
      left: side === "right" ? left + width * (1 - share) : left,
      top: side === "below" ? top + height * (1 - share) : top,
      width: side === "left" || side === "right" ? width * share : width,
      height: side === "above" || side === "below" ? height * share : height,
    });
    const can = (place: Place, where: Omit<Drag, "place">) => (page.canMove(what, place) ? { place, ...where } : nowhere);

    const rim = [["above", y - all.top, TOP], ["left", x - all.left, RIM], ["right", all.right - x, RIM], ["below", all.bottom - y, RIM]] as const;
    const side = rim.find(([, distance, near]) => distance < near)?.[0];
    if (side) return can({ beside: null, side }, half(all, side, 0.2));

    const box = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-card]");
    const card = cards.find(({ id }) => id === box?.dataset.card);
    if (!box || !card) return nowhere;
    const from = cards.find((it) => ("panel" in what ? it.panels.includes(what.panel) : it.id === what.card));
    const canJoin = canShare(card) && from !== undefined && canShare(from);
    const place = box.getBoundingClientRect();
    const title = box.querySelector(".tabs, .heading")?.getBoundingClientRect();
    if (canJoin && title && y < title.bottom) {
      const tabs = [...box.querySelectorAll("[data-tab]")].map((tab) => tab.getBoundingClientRect());
      if (tabs.length === 0) return can({ into: card.id!, at: 1 }, boxOf(place));
      const next = tabs.findIndex((tab) => y < tab.bottom && x < tab.left + tab.width / 2);
      const at = next < 0 ? tabs.length : next;
      const beside = tabs[at] ?? tabs.at(-1)!;
      return can({ into: card.id!, at }, { left: (tabs[at] ? beside.left : beside.right) - 1, top: beside.top, width: 3, height: beside.height });
    }
    const zone = zoneAt((x - place.left) / place.width, (y - place.top) / place.height, canJoin);
    if (zone) return can({ beside: card.id!, side: zone }, half(place, zone, 0.5));
    return can({ into: card.id!, at: card.panels.length }, boxOf(place));
  }

  /** The way to a pane's menu that right-clicking its title is, and Shift+F10 on a tab. */
  function menuAsked(event: MouseEvent) {
    const at = event.target as Element;
    const box = at.closest<HTMLElement>("[data-card]");
    const card = cards.find(({ id }) => id === box?.dataset.card);
    if (!card || card.folded || !at.closest("[data-grip], .tabs, .heading") || at.closest("input, select")) return;
    event.preventDefault();
    const tab = at.closest<HTMLElement>("[data-tab]");
    if (tab) page.openTab(card, tab.dataset.tab as PanelName);
    const open = () => menu.open(card, tab ?? box!.querySelector<HTMLElement>("[data-grip]")!);
    // Some computers ask on the way down, and letting go outside a menu closes it.
    if (isDown) onceUp = open;
    else open();
  }

  function doubleClicked(event: MouseEvent) {
    const at = event.target as Element;
    const card = cards.find(({ id }) => id === at.closest<HTMLElement>("[data-card]")?.dataset.card);
    if (!card || card.folded || !at.closest(".tabs, .heading") || (at.closest("button, input, select, a") && !at.closest("[data-tab]"))) return;
    if (page.filling) page.fill(null);
    else page.fold(card, true);
    goTo(page.tab(card));
  }

  const size = (part: Part, way: Group["way"]) => {
    const gives = givesOf(part);
    if (gives === "fixed") return `flex: none`;
    if (gives === "fit") return (part as Card).height ? `flex: 0 1 ${(part as Card).height}rem; overflow-y: auto` : "flex: none";
    return `flex: ${part.grow ?? 1} 1 0; min-${way === "across" ? "width" : "height"}: ${leastOf(part, way, fits)}rem`;
  };
</script>

<!-- `foldedAs` is which way the title of a folded card goes: along a column, or down beside a row. -->
{#snippet draw(part: Part, way: Group["way"], foldedAs: "flat" | "upright" | null)}
  {const as = $derived(foldedAs ?? (isFolded(part) ? (way === "across" ? "upright" : "flat") : null))}
  {#if isGroup(part)}
    <div class={["group", part.way, { shut: as }]} data-part style={size(part, way)}>{@render inside(part, as)}</div>
  {:else if as}
    <div class={["pane", "folded", as]} data-part data-card={part.id} data-panels={part.panels.join(" ")} style={size(part, way)} style:--folded="{FOLDED}rem" {@attach markLong}
      onwheel={(event) => {
        // A mouse's wheel only turns up and down.
        if (as === "flat") event.currentTarget.scrollLeft += event.deltaY;
      }}>
      {#each part.panels as name (name)}
        <button data-tab={name} aria-expanded="false" data-explain={ABOUT[name]} data-does="Click to open it" onclick={() => open(part, name)}>
          {#if name === page.tab(part)}
            <svg viewBox="0 0 16 16" width="10" height="10" aria-hidden="true"><path d="M5.5 3 10.5 8 5.5 13" fill="none" stroke="currentColor" stroke-width="2" /></svg>
          {/if}
          {namesOf([name])}
        </button>
      {/each}
    </div>
  {:else}
    {const name = $derived(page.tab(part))}
    {const isFilling = $derived(page.filling === part.id)}
    <div
      class={["pane", { filling: isFilling, hides: page.filling && !isFilling }]}
      data-part
      data-card={part.id}
      data-panels={part.panels.join(" ")}
      style={size(part, way)}
      {@attach (givesOf(part) === "fit" || part.panels.includes("screen")) && watch(part)}
    >
      <div class="corner">
        {#if isFilling}<button class="small" onclick={() => { page.fill(null); goTo(name); }}>Back to its place</button>{/if}
        <button
          class="grip"
          data-grip
          aria-label="Arrange {namesOf([name])}"
          data-explain="debugger/panes"
          data-does="Click to move, fold or enlarge this one"
          aria-haspopup="dialog"
          onclick={(event) => menu.open(part, event.currentTarget)}
        >
          <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true">
            {#each [3.5, 8, 12.5] as y (y)}<circle cx="5.5" cy={y} r="1.25" /><circle cx="10.5" cy={y} r="1.25" />{/each}
          </svg>
        </button>
      </div>
      {#if part.tabs}
        <Tabs panels={part.panels} {panel} open={name} onopen={(name) => page.openTab(part, name)} running={machine.running} />
      {:else}
        {#each part.panels as name (name)}{@render panel(name)}{/each}
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet inside(group: Group, foldedAs: "flat" | "upright" | null)}
  {#each group.parts as part, index (part.id)}
    {#if index > 0}<Boundary {page} {group} index={index - 1} {fits} />{/if}
    {@render draw(part, group.way, foldedAs)}
  {/each}
{/snippet}

<svelte:window onpointerupcapture={lifted} onpointercancelcapture={lifted} />

<!-- The buttons and tabs in it do the same by keyboard. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class={["area", { filled: page.filling, dragged: drag, lost: drag && !drag.place }]}
  bind:this={area}
  onpointerdown={pressed}
  onclickcapture={(event) => {
    // Enter on a button is a click too, but not one from letting go.
    if (justDragged && event.detail > 0) event.stopPropagation();
    justDragged = false;
  }}
  ondblclick={doubleClicked}
  oncontextmenu={menuAsked}
>
  <div class={["group", "all", body.way]}>{@render inside(body, null)}</div>
</div>
<PaneMenu bind:this={menu} {page} ondone={goTo} />
<p class="unseen" role="status" data-testid="panes">{page.said}</p>

{#if drag?.place}
  <div class="target" style:left="{drag.left}px" style:top="{drag.top}px" style:width="{drag.width}px" style:height="{drag.height}px"></div>
{/if}

<style>
  .area {
    position: relative;
    display: flex;
    flex: 1;
    min-height: 0;
    overflow: auto;
    border-top: 1px solid var(--line);
  }

  .filled {
    overflow: hidden;
  }

  .group {
    display: flex;
    min-width: 0;
    min-height: 0;
  }

  .all {
    flex: 1;
  }

  .shut {
    background: var(--bar);
  }

  .down {
    flex-direction: column;
  }

  .pane {
    --corner: 1.5rem;
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: var(--surface);
  }

  /* A list is as high as its pane, as the rest of it would be cut off and out of reach. */
  .pane :global(.rows) {
    min-height: 0;
  }

  /* The picture can shrink, but what is under it can't. */
  .pane:has(> :global(.fit)) {
    min-height: min-content !important;
  }

  .hides {
    visibility: hidden;
  }

  .filling {
    --corner: 9.5rem;
    position: absolute;
    z-index: 2;
    inset: 0;
  }

  .corner {
    position: absolute;
    z-index: 1;
    top: 0;
    right: 0.25rem;
    display: flex;
    align-items: center;
    gap: 0.25rem;
    height: 1.875rem;
  }

  .corner .small {
    min-height: 1.5rem;
  }

  .grip {
    width: 1.5rem;
    min-height: 1.5rem;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    cursor: grab;
    touch-action: none;
  }

  /* On the picture's black border, light or dark. */
  .pane:has(> :global(.fit)) .grip:not(:hover) {
    color: #a39a90;
  }

  .grip:hover {
    background: var(--sunken);
    color: var(--text);
  }

  .area :global(.heading) {
    touch-action: none;
    user-select: none;
  }

  .folded {
    flex-direction: row;
    align-items: center;
    background: var(--bar);
  }

  .flat {
    height: var(--folded);
    padding: 0 0.375rem;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .upright {
    flex-direction: column;
    width: var(--folded);
    padding: 0.375rem 0;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .folded button {
    flex: none;
    gap: 0.25rem;
    min-height: 1.5rem;
    padding: 0 0.4375rem;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--muted);
    font-size: var(--small);
    white-space: nowrap;
    touch-action: none;
  }

  /* Where they don't all fit, a finger scrolls along them, and drags one out sideways. */
  .flat:global([data-long]) button {
    touch-action: pan-x;
  }

  .upright:global([data-long]) button {
    touch-action: pan-y;
  }

  .folded button:hover {
    background: var(--sunken);
    color: var(--text);
  }

  .upright button {
    width: 1.5rem;
    min-height: 0;
    padding: 0.4375rem 0;
    writing-mode: vertical-rl;
  }

  .upright svg {
    rotate: 90deg;
  }

  .dragged,
  .dragged :global(*) {
    cursor: grabbing !important;
    user-select: none;
  }

  .lost,
  .lost :global(*) {
    cursor: no-drop !important;
  }

  .target {
    position: fixed;
    z-index: 5;
    border: 2px solid var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    pointer-events: none;
  }
</style>
