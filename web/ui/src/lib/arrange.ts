/**
 * How people arrange the panes of a view: sizes, folding and moving. The arrangement is
 * the same tree of rows, columns and cards as in `views.ts`, and everything here takes one
 * and gives back another. Nothing here knows about the page or the browser.
 *
 * It holds every panel of the view exactly once, those of the other computer too.
 * `viewOn` leaves out what isn't there at the moment.
 */
import { apart, cardsOf, isGroup, TABS, type Card, type Group, type PanelName, type Part, type Setting } from "./views";

export type Side = "left" | "right" | "above" | "below";

/** What to move: one panel, or a card with all that is in it. */
export type Moved = { panel: PanelName } | { card: string };

/** Where to: beside a card, or beside everything with null, or among a card's tabs, counted as they show. */
export type Place = { beside: string | null; side: Side } | { into: string; at: number };

/** Those as high as what is in them, as long as they are above or below something. */
const FITS: PanelName[] = ["registers", "next"];

/** The least that a pane can be, in rems: its title and a row, and some of a line of code. */
export const LEAST = { down: 3.75, across: 8 };

/** How much is left of a folded one. */
export const FOLDED = 1.875;

/** Whether a card can be in tabs with others. The screen can't, as a game needs it for its keys. */
export const canShare = (card: Card): boolean => !card.panels.includes("screen");

/** What a card is called: by its panels, as many as fit in a sentence. */
export const titleOf = ({ panels }: Card): string => namesOf(panels);

export function namesOf(panels: PanelName[]): string {
  const names = panels.map((panel) => TABS[panel] ?? "Screen");
  return names.length > 3 ? `${names.slice(0, 2).join(", ")} and ${names.length - 2} more` : names.join(", ");
}

/** Every part, with the group it is in. */
function walk(group: Group): { part: Part; parent: Group }[] {
  return group.parts.flatMap((part) => [{ part, parent: group }, ...(isGroup(part) ? walk(part) : [])]);
}

const find = (body: Group, id: string) => walk(body).find(({ part }) => part.id === id);

/** The card with that id, if there is one. */
export const cardAt = (body: Group, id: string): Card | undefined => cardsOf(body).find((card) => card.id === id);

const mean = (parts: Part[]): number => {
  const shares = parts.flatMap(({ grow }) => grow ?? []);
  return shares.length > 0 ? shares.reduce((sum, share) => sum + share, 0) / shares.length : 1;
};

/** An id that nothing has yet, nor the card that is about to go there. */
function freshId(body: Group, card?: Card): string {
  const taken = new Set([body.id, card?.id, ...walk(body).map(({ part }) => part.id)]);
  let count = 1;
  while (taken.has(`own-${count}`)) count++;
  return `own-${count}`;
}

// Sizes

/** How a pane's size can change: with its share of the room, only if nothing else can, or not at all. */
export type Gives = "share" | "fit" | "fixed";

/** A pane along a row or column, in any unit. */
export interface Span {
  size: number;
  least: number;
  gives: Gives;
}

/**
 * The sizes after a boundary has moved. What one side gains the other gives, the nearest
 * first, and none gets smaller than its least. One that fits its contents moves along, unless there is
 * nothing else on that side to change.
 */
export function pushed(spans: Span[], boundary: number, by: number): number[] {
  const sizes = spans.map(({ size }) => size);
  const [before, after] = sides(spans, boundary);
  const [gains, gives] = by > 0 ? [before, after] : [after, before];
  if (gains.length === 0) return sizes;
  let left = Math.abs(by);
  for (const index of gives) {
    const given = Math.min(left, Math.max(0, sizes[index] - spans[index].least));
    sizes[index] -= given;
    left -= given;
  }
  sizes[gains[0]] += Math.abs(by) - left;
  return sizes;
}

/** Which panes a boundary changes on each side of it, the nearest first. */
function sides(spans: Pick<Span, "gives">[], boundary: number): [number[], number[]] {
  const all = spans.map((_, index) => index);
  const usable = (side: number[]) => {
    const [shares, fits] = (["share", "fit"] as const).map((kind) => side.filter((index) => spans[index].gives === kind));
    return shares.length > 0 ? shares : fits;
  };
  return [usable(all.slice(0, boundary + 1).reverse()), usable(all.slice(boundary + 1))];
}

/** The two panes that a boundary is really between, or null if it can't move. */
export function between(gives: Gives[], boundary: number): [number, number] | null {
  const [before, after] = sides(gives.map((it) => ({ gives: it })), boundary);
  return before.length > 0 && after.length > 0 ? [before[0], after[0]] : null;
}

/** Whether only the title of all that is in a part shows. */
export const isFolded = (part: Part): boolean => cardsOf(part).every(({ folded }) => folded);

/** How a part of a group can change size. */
export const givesOf = (part: Part): Gives =>
  isFolded(part) ? "fixed" : part.grow !== undefined || isGroup(part) ? "share" : "fit";

/**
 * The least that a part needs in one direction, in rems. `fits` says how high a card is that fits its
 * contents, or the least that a screen can be with what is under it.
 */
export function leastOf(part: Part, way: Group["way"], fits: (card: Card) => number = () => LEAST.down): number {
  if (isFolded(part)) return FOLDED;
  if (!isGroup(part)) {
    if (way === "across") return LEAST.across;
    if (part.panels.includes("screen")) return Math.max(LEAST.down, fits(part));
    return part.grow === undefined ? (part.height ?? fits(part)) : LEAST.down;
  }
  const inside = part.parts.map((inner) => leastOf(inner, way, fits));
  return part.way === way ? inside.reduce((sum, least) => sum + least, 0) : Math.max(...inside);
}

/** Take the sizes of a group's parts, by id: a share for most, or a height in rems for one that fits its contents. */
export function resized(body: Group, group: string, sizes: Record<string, { grow: number } | { height: number }>): Group {
  const next = structuredClone(body);
  const holder = next.id === group ? next : find(next, group)?.part;
  if (!holder) return body;
  if (isGroup(holder)) {
    holder.sized = true;
    for (const part of holder.parts) Object.assign(part, sizes[part.id!]);
  } else if (holder.beside) {
    // One card, whose panels are beside each other only where there is room.
    holder.beside = holder.beside.map((share, index) => {
      const size = sizes[`${group} ${holder.panels[index]}`];
      return size && "grow" in size ? size.grow : share;
    });
  }
  return next;
}

/**
 * Put one boundary back: each side of it gets the share of the room that it has in the view's usual
 * arrangement, or an even one if the panes beside it aren't neighbors there. `shown` and `usual` are as `viewOn`
 * gives them. Panes that are already as they usually are stay so, and other boundaries move only if they must.
 */
export function evened(body: Group, shown: Group, usual: Group, group: string, boundary: number): Group {
  const holder = shown.id === group ? shown : find(shown, group)?.part;
  if (!holder || !isGroup(holder)) return body;
  const pair = between(holder.parts.map(givesOf), boundary);
  if (!pair) return body;
  const parts = pair.map((index) => holder.parts[index]);
  const fits = parts.filter((part) => givesOf(part) === "fit").map(({ id }) => id);
  if (fits.length > 0) {
    const next = structuredClone(body);
    for (const { part } of walk(next)) if (fits.includes(part.id)) delete (part as Card).height;
    return next;
  }
  const were = holder.parts.map(({ id }) => find(usual, id!));
  const [one, other] = pair.map((index) => were[index]?.parent.id);
  const wereTogether = one !== undefined && one === other;
  const sum = (sizes: number[]) => sizes.reduce((sum, size) => sum + size, 0);
  // The nearest first.
  const both = sides(holder.parts.map((part) => ({ gives: givesOf(part) })), boundary);
  const grows = holder.parts.map(({ grow }) => grow);
  const isUsual = (index: number) => wereTogether && were[index]?.parent.id === one;
  // One that isn't there usually would have as much as the others do.
  const others = mean(both.flat().filter(isUsual).map((index) => were[index]!.part));
  const share = (index: number) => (isUsual(index) ? (were[index]!.part.grow ?? 1) : others);
  const scale = sum(both.flat().map((index) => grows[index]!)) / sum(both.flat().map(share));
  for (const side of both) {
    let gains = sum(side.map((index) => share(index) * scale - grows[index]!));
    for (const index of side) {
      const lacks = share(index) * scale - grows[index]!;
      if (lacks * gains <= 0) continue;
      const by = Math.abs(lacks) < Math.abs(gains) ? lacks : gains;
      grows[index]! += by;
      gains -= by;
    }
  }
  return resized(body, group, Object.fromEntries(holder.parts.flatMap(({ id }, index) => (grows[index] === undefined ? [] : [[id!, { grow: grows[index] }]]))));
}

// Folding and moving

/**
 * Panels that are beside each other only while there is room become panes of their own once
 * someone folds or moves one, as they have chosen that place for it.
 */
function settled(body: Group, { isWide, hasSource }: Setting, ids: string[], panel?: PanelName): Group {
  const next = structuredClone(body);
  if (!isWide || !hasSource) return next;
  for (const { part, parent } of walk(next)) {
    if (isGroup(part) || !part.beside || part.folded) continue;
    const parts = apart(part);
    if (!parts.some(({ id, panels }) => ids.includes(id!) || (panel && panels.includes(panel)))) continue;
    parent.parts[parent.parts.indexOf(part)] = { id: part.id, way: "across", parts, grow: part.grow };
  }
  return next;
}

export function folded(body: Group, card: string, fold: boolean, setting: Setting): Group {
  const next = settled(body, setting, [card]);
  const it = cardAt(next, card);
  if (!it) return body;
  if (fold) it.folded = true;
  else delete it.folded;
  return next;
}

/** Whether moving something there would change nothing, or can't be done. `shown` is as `viewOn` gives it. */
export function isPointless(shown: Group, what: Moved, place: Place): boolean {
  const cards = cardsOf(shown);
  const from = cards.find((card) => ("panel" in what ? card.panels.includes(what.panel) : card.id === what.card));
  if (!from) return true;
  const isWhole = "card" in what || from.panels.length === 1;
  if ("into" in place) {
    const to = cards.find(({ id }) => id === place.into);
    if (!to || !canShare(to) || !canShare(from)) return true;
    if (to !== from) return false;
    if (isWhole) return true;
    const at = from.panels.indexOf((what as { panel: PanelName }).panel);
    return place.at === at || place.at === at + 1;
  }
  if (place.beside === null) return isWhole && cards.length === 1;
  return !cards.some(({ id }) => id === place.beside) || (isWhole && from.id === place.beside);
}

/** Move a panel, or a whole card, to another place. */
export function moved(body: Group, shown: Group, what: Moved, place: Place, setting: Setting): Group {
  if (isPointless(shown, what, place)) return body;
  const target = "into" in place ? place.into : place.beside;
  const ids = [target ?? "", "card" in what ? what.card : ""];
  const next = settled(body, setting, ids, "panel" in what ? what.panel : undefined);
  const from = cardsOf(next).find((card) => ("panel" in what ? card.panels.includes(what.panel) : card.id === what.card))!;
  const to = target === null ? null : cardAt(next, target)!;

  if ("into" in place) {
    const order = cardsOf(shown).find(({ id }) => id === target)!.panels;
    const moving = "panel" in what ? [what.panel] : cardsOf(shown).find(({ id }) => id === what.card)!.panels;
    // Those that don't show at the moment come too.
    const hidden = "panel" in what ? [] : from.panels.filter((panel) => !moving.includes(panel));
    const before = order.slice(0, place.at).filter((panel) => !moving.includes(panel));
    const after = order.slice(place.at).filter((panel) => !moving.includes(panel));
    const isNes = setting.computer === "nes";
    // An order chosen on an NES is only for there, as what it opens with means nothing on a C64.
    if (!isNes || from !== to) to!.panels = placed(to!.panels, [...moving, ...hidden], before.at(-1));
    if (isNes) to!.onNes = [...before, ...moving, ...after];
    else if (to!.onNes) to!.onNes = placed(to!.onNes, moving, before.at(-1));
    delete to!.folded;
    delete to!.beside;
    if (from !== to) take(from, [...moving, ...hidden]);
    return tidied(next);
  }

  const taken = "panel" in what ? [what.panel] : [...from.panels];
  const isWhole = taken.length === from.panels.length;
  const card: Card = { id: freshId(next), panels: taken };
  if (isWhole) {
    if (from.onNes) card.onNes = from.onNes;
    // It is the same one, in another place.
    card.id = from.id;
    from.id = "";
    if (from === to) return body;
  }
  take(from, taken);
  putBeside(next, card, to, place.side);
  return tidied(next);
}

/** Panels with some of them moved to just after another, or to the start. */
function placed(panels: PanelName[], moving: PanelName[], after: PanelName | undefined): PanelName[] {
  const rest = panels.filter((panel) => !moving.includes(panel));
  const at = after === undefined ? 0 : rest.indexOf(after) + 1;
  return [...rest.slice(0, at), ...moving, ...rest.slice(at)];
}

/** Take panels out of a card. */
function take(card: Card, panels: PanelName[]): void {
  const { beside } = card;
  const stays = (panel: PanelName) => !panels.includes(panel);
  // One in tabs with others leaves them their places.
  if (beside && card.panels.every((panel, index) => stays(panel) || beside[index] === 0)) {
    card.beside = beside.filter((_, index) => stays(card.panels[index]));
  } else delete card.beside;
  card.panels = card.panels.filter(stays);
  if (card.onNes) card.onNes = card.onNes.filter(stays);
}

/** Put a card beside another, or with null, beside everything. */
function putBeside(body: Group, card: Card, target: Card | null, side: Side): void {
  const way = side === "left" || side === "right" ? "across" : "down";
  const isFirst = side === "left" || side === "above";
  const pair = (one: Part) => (isFirst ? [card, one] : [one, card]);
  if (!target) {
    if (body.way !== way) {
      const inside: Group = { ...body, id: freshId(body, card), grow: 3 };
      card.grow = 1;
      delete body.sized;
      Object.assign(body, { way, parts: pair(inside) });
    } else {
      card.grow = mean(body.parts);
      body.parts = isFirst ? [card, ...body.parts] : [...body.parts, card];
    }
    return;
  }
  const { parent } = find(body, target.id!)!;
  const at = parent.parts.indexOf(target);
  if (parent.way === way) {
    // They share the room that it had.
    if (target.grow !== undefined) card.grow = target.grow = target.grow / 2;
    else card.grow = mean(parent.parts);
    parent.parts.splice(at, 1, ...pair(target));
  } else {
    const group: Group = { id: freshId(body, card), way, grow: target.grow ?? mean(parent.parts), parts: pair(target) };
    card.grow = target.grow = 1;
    parent.parts[at] = group;
  }
}

/** Take away what is empty, and groups that do nothing. */
function tidied(body: Group): Group {
  const parts = body.parts.flatMap((part): Part[] => {
    if (!isGroup(part)) return part.panels.length > 0 ? [part] : [];
    const inner = tidied(part);
    if (inner.parts.length <= 1) return inner.parts.map((only) => ({ ...only, grow: part.grow }));
    if (inner.way !== body.way) return [inner];
    // A row in a row is one row.
    const all = inner.parts.reduce((sum, { grow }) => sum + (grow ?? 0), 0) || 1;
    return inner.parts.map((it) => (it.grow === undefined ? it : { ...it, grow: (it.grow * (part.grow ?? 1)) / all }));
  });
  if (parts.length === 1 && isGroup(parts[0])) return { ...parts[0], grow: body.grow };
  for (const part of parts) {
    if (!isGroup(part)) {
      if (part.panels.length > 1) part.tabs = true;
      else delete part.tabs;
    }
    const fits = body.way === "down" && !isGroup(part) && part.panels.every((panel) => FITS.includes(panel));
    if (fits) delete part.grow;
    else {
      part.grow ??= mean(parts);
      if (!isGroup(part)) delete part.height;
    }
  }
  // Something has to take the room that is left.
  if (parts.length > 0 && parts.every(({ grow }) => grow === undefined)) parts.at(-1)!.grow = 1;
  return { ...body, parts };
}

// Where the mouse is

/** How near to an edge, as a share of the card, means beside it and not in it. */
const EDGE = 0.3;

/** What a place inside a card means, with both numbers from 0 to 1. Null is in the card with its other tabs. */
export function zoneAt(x: number, y: number, canJoin: boolean): Side | null {
  const near: [Side, number][] = [["left", x], ["right", 1 - x], ["above", y], ["below", 1 - y]];
  const [side, distance] = near.reduce((one, other) => (other[1] < one[1] ? other : one));
  return canJoin && distance > EDGE ? null : side;
}

// Keeping one

/**
 * Make sense of what was kept, perhaps by an older or newer version of the page. Panels it doesn't know are
 * dropped, and new ones go where they usually are. Null if it is no arrangement at all.
 */
export function mended(kept: unknown, usual: Group): Group | null {
  const missing = new Set(cardsOf(usual).flatMap(({ panels }) => panels));
  const ids = new Set<string>();
  const isRecord = (it: unknown): it is Record<string, unknown> => typeof it === "object" && it !== null;
  const isSize = (it: unknown): it is number => typeof it === "number" && it > 0 && it < 1e6;
  const read = (it: unknown): Part[] => {
    if (!isRecord(it)) return [];
    const base: Partial<Card> = {};
    if (typeof it.id === "string" && it.id && !ids.has(it.id)) ids.add((base.id = it.id));
    if (isSize(it.grow)) base.grow = it.grow;
    if (isSize(it.besideLesson)) base.besideLesson = it.besideLesson;
    if (Array.isArray(it.parts) && (it.way === "across" || it.way === "down")) {
      return [{ ...base, way: it.way, parts: it.parts.flatMap(read), ...(it.sized === true ? { sized: true } : {}) }];
    }
    if (!Array.isArray(it.panels)) return [];
    const isAlone = it.panels.length === 1;
    // Each only once, and the screen by itself.
    const panels = it.panels.filter((panel) => (panel !== "screen" || isAlone) && missing.delete(panel));
    if (panels.length === 0) return [];
    const card: Card = { ...base, panels };
    if (isSize(it.height)) card.height = it.height;
    if (it.folded === true) card.folded = true;
    if (Array.isArray(it.onNes)) card.onNes = it.onNes.filter((panel, index, all) => panels.includes(panel) && all.indexOf(panel) === index);
    const { beside } = it;
    if (Array.isArray(beside) && beside.length === it.panels.length && panels.length === beside.length && beside.every((share, index) => isSize(share) || (share === 0 && index > 0))) card.beside = beside;
    return [card];
  };
  const [body] = read(kept);
  if (!body || !isGroup(body) || cardsOf(body).length === 0) return null;
  for (const { part } of [{ part: body as Part }, ...walk(body)]) part.id ??= freshId(body);
  for (const panel of missing) bringIn(body, panel, usual);
  return tidied(body);
}

/** Put a panel that an arrangement doesn't have where it usually is, as nearly as that can be done. */
function bringIn(body: Group, panel: PanelName, usual: Group): void {
  const all = cardsOf(usual);
  const home = all.find(({ panels }) => panels.includes(panel))!;
  const holds = (name: PanelName) => cardsOf(body).find(({ panels }) => panels.includes(name));
  const at = home.panels.indexOf(panel);
  for (const neighbor of [...home.panels.slice(0, at).reverse(), ...home.panels.slice(at + 1)]) {
    const card = holds(neighbor);
    if (!card) continue;
    card.panels = placed(card.panels, [panel], neighbor);
    // In tabs with that one, it needs no room of its own.
    if (home.beside?.[at] === 0) card.beside?.splice(card.panels.indexOf(panel), 0, 0);
    else delete card.beside;
    return;
  }
  // It has a place of its own. Look for what is beside that.
  const card: Card = { id: freshId(body), panels: [panel] };
  const { parent } = find(usual, home.id!)!;
  const index = parent.parts.indexOf(home);
  const isAcross = parent.way === "across";
  for (const [part, side] of [
    [parent.parts[index - 1], isAcross ? "right" : "below"],
    [parent.parts[index + 1], isAcross ? "left" : "above"],
  ] as const) {
    const target = part && cardsOf(part).flatMap(({ panels }) => panels).map(holds).find((it) => it);
    if (target) return putBeside(body, card, target, side);
  }
  putBeside(body, card, null, "right");
}
