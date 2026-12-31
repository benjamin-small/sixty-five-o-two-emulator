export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

type Size = Pick<Box, "width" | "height">;

/** How far it stays from what it is about, and from the window's edge. */
const GAP = 6;
const EDGE = 8;

/**
 * Where to put a card of some size, so that it is in the window and doesn't cover `clear`, which is what
 * someone is looking at. What is in a list gets it to the side, as the lines above and below matter too.
 */
export function placeBy(clear: Box, card: Size, window: Size, beside: boolean): { left: number; top: number } {
  const across = (left: number) => Math.max(EDGE, Math.min(left, window.width - EDGE - card.width));
  const down = (top: number) => Math.max(EDGE, Math.min(top, window.height - EDGE - card.height));
  const [right, bottom] = [clear.left + clear.width, clear.top + clear.height];
  const sides = [
    { room: window.width - EDGE - right - GAP - card.width, left: right + GAP, top: down(clear.top) },
    { room: clear.left - GAP - EDGE - card.width, left: clear.left - GAP - card.width, top: down(clear.top) },
  ];
  const ends = [
    { room: window.height - EDGE - bottom - GAP - card.height, left: across(clear.left), top: bottom + GAP },
    { room: clear.top - GAP - EDGE - card.height, left: across(clear.left), top: clear.top - GAP - card.height },
  ];
  const ways = beside ? [...sides, ...ends] : [...ends, ...sides];
  const best = ways.find(({ room }) => room >= 0) ?? ways.toSorted((one, other) => other.room - one.room)[0];
  return { left: across(best.left), top: down(best.top) };
}
