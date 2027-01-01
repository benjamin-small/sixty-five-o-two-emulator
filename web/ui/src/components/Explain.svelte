<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { explain } from "../lib/explain";
  import { type Asked, askAbout, setting } from "../lib/explaining.svelte";
  import { loadLibrary, theLibrary } from "../lib/library.svelte";
  import type { Machine } from "../lib/machine.svelte";
  import Explanation from "./Explanation.svelte";

  let { machine }: { machine: Machine } = $props();

  // How long to rest on something, in milliseconds
  const REST = 500;
  /** Once a card shows, going to the next thing is quicker. */
  const NEXT = 200;
  /** How long the way from a thing to its card may take. */
  const LEAVE = 300;
  const PRESS = 500;
  /** How far a finger may slip, in pixels. */
  const SLIP = 10;
  /** A list that scrolls this soon after someone turned the wheel or dropped something was scrolled by them. */
  const RECENT = 1000;
  /** The keys that go from one thing to another. */
  const GOES = /^(Arrow|Page|Home$|End$|Tab$)/;

  const id = $props.id();
  /** What the mouse or the keyboard rests on, with what it is about. */
  let passing: (Asked & { element: HTMLElement; byKey: boolean }) | null = $state.raw(null);
  /** What someone asked more about. It stays. */
  let kept: Asked | null = $state.raw(null);
  /** Where to give the keyboard back to. */
  let origin: HTMLElement | null = null;
  /** The element that the mouse is at, and one that was clicked, which needs no more explaining. */
  let at: HTMLElement | null = null;
  let done: HTMLElement | null = null;
  let timer = 0;
  /** Where the mouse is, and when someone last turned its wheel or dropped something. */
  let mouse = { x: -1, y: -1 };
  let turned = -Infinity;
  /** Whether the timer waits for a list to stand still, and then sees what is under the mouse. */
  let settling = false;
  /** Where a button went down away from the cards, and whether something is being dragged from there. */
  let held: { x: number; y: number } | null = null;
  let dragging = $state(false);
  let press: { timer: number; x: number; y: number } | null = null;
  let pressed = false;
  /** Whether focus is only being given back, which asks for nothing. */
  let returning = false;
  /** Whether the last key was one that goes from thing to thing. Others can move focus too, as when a dialog closes. */
  let going = true;

  // Not needed for the first picture. If they don't come, asking for one says so.
  onMount(() => void loadLibrary().catch(() => {}));

  const cardAt = (target: EventTarget | null) => (target instanceof Element ? target.closest("[data-explanation]") : null);
  const thingAt = (target: EventTarget | null) => (target instanceof Element ? target.closest<HTMLElement>("[data-explain]") : null);

  function stop() {
    clearTimeout(timer);
    timer = 0;
  }

  function later(wait: number, then: () => void) {
    stop();
    settling = false;
    timer = window.setTimeout(then, wait);
  }

  function pass(element: HTMLElement, byKey = false) {
    // The keyboard can be at it only for a moment, as when a dialog closes and the screen is next.
    if (!element.isConnected || (byKey && !element.matches(":focus-within"))) return;
    if (!theLibrary()) {
      // Still on its way. Someone who goes on resting there sees it when it comes.
      const since = timer;
      loadLibrary().then(() => since === timer && pass(element, byKey), () => {});
      return;
    }
    const asked = askAbout(element);
    if (!asked || !explain(machine, asked.subject)) return leave();
    passing = { ...asked, element, byKey };
  }

  function leave() {
    stop();
    passing = null;
  }

  async function keep(asked: Asked | null, from: HTMLElement | null) {
    try {
      await loadLibrary();
    } catch {
      machine.problem = "The explanations didn't arrive. Reload the page to try again.";
      return;
    }
    if (!asked || !explain(machine, asked.subject)) return;
    leave();
    // From within a card, the way back stays what it was.
    if (!kept || (from && !cardAt(from))) origin = from;
    // A new card each time, so that none has another's way back.
    kept = { ...asked };
  }

  function close() {
    kept = null;
    // Without a line of its own that shows, focus goes nowhere useful.
    returning = true;
    if (origin?.isConnected) origin.focus({ preventScroll: true });
    returning = false;
    origin = null;
  }

  // What the keyboard is at is described by its card, for screen readers.
  $effect(() => {
    if (!passing?.byKey) return;
    const { element } = passing;
    const target = element.matches(":focus") ? element : (element.querySelector<HTMLElement>(":focus") ?? element);
    const before = target.getAttribute("aria-describedby");
    target.setAttribute("aria-describedby", [before, `${id}-short`].filter(Boolean).join(" "));
    return () => (before === null ? target.removeAttribute("aria-describedby") : target.setAttribute("aria-describedby", before));
  });

  // The list under it can move, and then it is about something else.
  $effect(() => {
    machine.look;
    untrack(() => {
      if (passing && !passing.element.isConnected && !document.querySelector("[data-explanation]:hover")) leave();
    });
  });

  // Some browsers round where it is when they say what came to it.
  const isAtMouse = (event: PointerEvent) => Math.abs(event.clientX - mouse.x) < 1 && Math.abs(event.clientY - mouse.y) < 1;

  function over(event: PointerEvent) {
    if (event.pointerType === "touch") return;
    const isStill = isAtMouse(event);
    mouse = { x: event.clientX, y: event.clientY };
    if (event.buttons !== 0) return;
    // Something came to it, such as the next line of a program that runs. Nobody pointed at that.
    if (isStill) {
      if (!passing && !settling) stop();
      at = null;
      return;
    }
    if (cardAt(event.target)) return void (stop(), (at = passing?.element ?? null));
    const thing = thingAt(event.target);
    if (thing === at) return;
    at = thing;
    if (thing !== done) done = null;
    if (thing && thing === passing?.element) return stop();
    if (thing && !done && setting.onPointing) later(passing ? NEXT : REST, () => pass(thing));
    else if (passing && !passing.byKey) later(LEAVE, leave);
    else stop();
  }

  function down(event: PointerEvent) {
    if (cardAt(event.target)) return;
    done = at = thingAt(event.target);
    leave();
    held = { x: event.clientX, y: event.clientY };
    if (event.pointerType !== "touch") return;
    // A finger that taps elsewhere has read enough.
    if (kept) kept = null;
    if (!done) return;
    const thing = done;
    press = {
      x: event.clientX, y: event.clientY,
      timer: window.setTimeout(() => {
        press = null;
        pressed = true;
        keep(askAbout(thing), null);
      }, PRESS),
    };
  }

  function letGo() {
    if (press) clearTimeout(press.timer);
    press = null;
  }

  function up() {
    if (dragging) turned = performance.now();
    letGo();
    held = null;
    dragging = false;
  }

  function move(event: PointerEvent) {
    const isFar = (from: { x: number; y: number }) => Math.hypot(event.clientX - from.x, event.clientY - from.y) > SLIP;
    if (press && isFar(press)) letGo();
    // A card would be in the way of where it is going.
    if (held && isFar(held)) dragging = true;
    if (!isAtMouse(event)) over(event);
  }

  function click(event: MouseEvent) {
    // Lifting the finger after a long press isn't a tap.
    const isOver = pressed;
    pressed = false;
    if (cardAt(event.target)) return;
    const found = thingAt(event.target);
    // In the list of everything, a click has nothing else to do.
    const thing = setting.onTapping || found?.dataset.opens !== undefined ? found : null;
    if (!isOver && !thing) return;
    event.preventDefault();
    event.stopPropagation();
    if (isOver || !thing) return;
    // Enter in a box can click something else, and then the box is what to go back to.
    const { activeElement } = document;
    const isByKey = event.detail === 0 && activeElement instanceof HTMLElement;
    keep(askAbout(thing), isByKey ? activeElement : thing.matches(":focus") ? thing : null);
  }

  // What can be explained shows itself.
  $effect(() => {
    document.documentElement.classList.toggle("explaining", setting.onTapping);
  });

  function focus(event: FocusEvent) {
    const thing = thingAt(event.target);
    // In a list the arrow keys would show one after another. There, `?` asks.
    const isInList = event.target instanceof Element && event.target.closest("[role=grid], [role=listbox]");
    if (!thing || returning || !going || isInList || !setting.onPointing || !(event.target as Element).matches(":focus-visible")) return;
    later(REST, () => pass(thing, true));
  }

  function blur() {
    if (passing?.byKey) leave();
  }

  /** In a list of lines, the chosen one or the one that runs next. */
  function lineOf(element: Element | null): HTMLElement | null {
    if (!element?.matches("[role=listbox]")) return null;
    return element.querySelector<HTMLElement>("[aria-selected=true]") ?? element.querySelector<HTMLElement>("[aria-current]");
  }

  /** What else a line has a card for, each once, as the keyboard can't get to them one by one. */
  function othersIn(line: HTMLElement, { subject }: Asked): Asked["others"] {
    const main = explain(machine, subject);
    const names = new Set([main?.name, ...(main?.links.map(({ name }) => name) ?? [])]);
    // In the code, its name is a line of its own.
    const above = line.previousElementSibling?.matches(".name") ? line.previousElementSibling.querySelectorAll<HTMLElement>("[data-explain]") : [];
    return [...above, ...line.querySelectorAll<HTMLElement>("[data-explain]")].flatMap((element) => {
      const other = askAbout(element)?.subject;
      const about = other && explain(machine, other);
      if (!about) return [];
      const name = (other.kind === "name" && about.now?.title) || about.name;
      if (names.has(name)) return [];
      names.add(name);
      return [{ subject: other, name }];
    });
  }

  /** What the keyboard is at: in the code, the chosen line or the one that runs next. Or else the pane it is in. */
  function focused(): HTMLElement | null {
    const element = document.activeElement;
    if (!(element instanceof HTMLElement) || element === document.body) return null;
    const line = lineOf(element);
    // A line of data or of source may have no instruction. The space beside it is about breakpoints.
    const inLine = line?.querySelector<HTMLElement>("[data-explain=instruction]") ?? line?.querySelector<HTMLElement>("[data-explain]:not(.gutter)");
    return inLine ?? element.closest<HTMLElement>("[data-explain]") ?? titleOf(element);
  }

  /** The tab or the title of the pane that something is in. */
  function titleOf(element: HTMLElement): HTMLElement | null {
    const tab = element.closest("[role=tabpanel]")?.getAttribute("aria-labelledby");
    return tab ? document.getElementById(tab) : (element.closest("section")?.querySelector<HTMLElement>("h2[data-explain]") ?? null);
  }

  /** What it is about has moved, unless some other list did, as the code does while a program runs. */
  function scrolled({ target }: Event) {
    const element = passing?.element ?? at;
    if (element && target instanceof Node && target.contains(element)) {
      leave();
      // Or someone who moves on the same thing would have to leave it first.
      at = null;
    }
    if (performance.now() - turned > RECENT || !setting.onPointing) return;
    // Once it stands still, the mouse rests on something again.
    later(REST, () => {
      const thing = thingAt(document.elementFromPoint(mouse.x, mouse.y));
      if (thing && thing !== done) pass((at = thing));
    });
    settling = true;
  }

  function keyDown(event: KeyboardEvent) {
    going = GOES.test(event.key);
    // Someone who goes on by keyboard has left what the mouse is at, and `?` is no longer about that.
    if (passing && !passing.byKey && GOES.test(event.key) && !document.activeElement?.closest("[role=application]")) leave();
    // While something is dragged, Escape is for that.
    if (dragging || document.querySelector("dialog[open]")) return;
    if (event.key === "Escape" && (passing || kept)) {
      if (passing) leave();
      else close();
    } else if (event.key === "Escape" && setting.onTapping) {
      setting.onTapping = false;
    } else if (event.key === "?" && !event.ctrlKey && !event.metaKey && !event.altKey) {
      const { activeElement } = document;
      // A game or a box for words gets what someone types there.
      if (activeElement?.closest("input:not([type=checkbox], [type=number]), textarea, [role=application], section[aria-label=Console]")) return;
      const thing = passing?.element ?? focused();
      if (!thing) return;
      const asked = askAbout(thing);
      const line = passing ? null : lineOf(activeElement);
      keep(asked && line ? { ...asked, others: othersIn(line, asked) } : asked, activeElement instanceof HTMLElement ? activeElement : null);
    } else return;
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<svelte:window
  onpointerovercapture={over}
  onpointerdowncapture={down}
  onpointermovecapture={move}
  onpointerupcapture={up}
  onpointercancelcapture={up}
  onclickcapture={click}
  oncontextmenucapture={(event) => pressed && event.preventDefault()}
  onfocusincapture={focus}
  onfocusoutcapture={blur}
  onkeydowncapture={keyDown}
  onscrollcapture={scrolled}
  onwheelcapture={() => (turned = performance.now())}
  onblur={leave}
/>
<svelte:document onpointerleave={() => passing && !passing.byKey && later(LEAVE, leave)} />

{#if kept}
  {#key kept}<Explanation {machine} asked={kept} id="{id}-kept" open away={dragging} onclose={close} />{/key}
{/if}
{#if passing}
  {#key passing}
    <Explanation {machine} asked={passing} {id}
      onopen={() => passing && keep(passing, document.activeElement instanceof HTMLElement ? document.activeElement : null)} />
  {/key}
{/if}
