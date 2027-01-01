import type { Block, Way } from "emu6502-wasm";

/**
 * Where to draw a routine's blocks and the lines between them. This only works out places:
 * it knows nothing about the page, and the sizes of the boxes come from whoever draws them.
 *
 * Blocks go in rows, each under all those that lead to it. A line that has further to go
 * than the next row, or back up to an earlier one, takes up a narrow place in each row that
 * it passes, as if it were a block there. That is why no line ever goes through one. Between
 * two rows, each line that has to go sideways does so at a height of its own.
 */

export interface Size {
  width: number;
  height: number;
}

/** A block, or the way out to another routine. */
export interface Box extends Size {
  /** Where its top left corner is. */
  x: number;
  y: number;
  /** Where the code it stands for starts. */
  address: number;
  /** What is in it, or null if it only names another routine. */
  block: Block | null;
}

export interface Wire {
  kind: Way["kind"];
  from: Box;
  to: Box;
  /** Its corners, from under one box to the top of another. Each part is level or upright. */
  points: { x: number; y: number }[];
}

export interface Drawing extends Size {
  /** The blocks in the order they came, and after them the ways out. */
  boxes: Box[];
  /** One for each way, in the same order. */
  wires: Wire[];
}

/** How far apart things are, in pixels. */
const BETWEEN = 24;
const BESIDE_LINE = 12;
/** How much of a row a line that passes takes up. */
const PASSING = 8;
/** Above and under the level parts of lines, with room for a word and for an arrow's head. */
const ABOVE = 18;
const UNDER = 16;
/** From one level part to the next. */
const APART = 8;
const SHORTEST = 30;
/** Where lines start under a block, and how far apart they arrive. */
const STARTS = 20;
const ARRIVES = 12;
/** Closer than this, two lines would look like one. */
const SAME = 4;

const TIMES_ORDERED = 12;
const TIMES_MOVED = 24;
/** How much more a line wants to be straight than a block wants to be under another. */
const STRAIGHT = 4;

/** Something with a place in a row: a box, or a line on its way past. */
interface Item {
  row: number;
  x: number;
  width: number;
  box: Box | null;
  /** What it is joined to in the row above and the one below. */
  above: Item[];
  below: Item[];
  /** For a line that turns around here, the block it starts or ends at. */
  beside: Item | null;
}

/** A line on its way, before it has corners. */
interface Path {
  from: Item;
  to: Item;
  kind: Way["kind"];
  /** Whether it goes back up. */
  isBack: boolean;
  /** What it passes, from one end to the other. */
  via: Item[];
  starts: number;
  arrives: number;
}

/** A line's way through the space between two rows. */
interface Turn {
  path: Path;
  /** Where it comes from and goes to. */
  from: number;
  to: number;
  /** Which of those ends are at the top of the space. The others are at the bottom. */
  high: number[];
  low: number[];
  /** How many level parts are above it. */
  depth: number;
}

/** Work out where to draw the blocks of a routine. The first is where it starts. */
export function draw(blocks: Block[], sizes: { block(block: Block): Size; out(address: number): Size }): Drawing {
  if (blocks.length === 0) return { boxes: [], wires: [], width: 0, height: 0 };
  const item = (row: number, box: Box | null): Item => ({ row, box, x: 0, width: box?.width ?? PASSING, above: [], below: [], beside: null });
  const place = (address: number, block: Block | null): Item =>
    item(0, { x: 0, y: 0, address, block, ...(block ? sizes.block(block) : sizes.out(address)) });

  const items = blocks.map((block) => place(block.start, block));
  const byStart = new Map(items.map((it) => [it.box!.address, it]));
  const paths: Path[] = [];
  const leaving = new Map<Item, Path[]>(items.map((it) => [it, []]));
  for (const from of [...items]) {
    const outs = new Map<number, Item>();
    for (const { to: address, kind, leaves } of from.box!.block!.ways) {
      let to = leaves ? undefined : byStart.get(address);
      if (!to) {
        to = outs.get(address) ?? place(address, null);
        if (!outs.has(address)) items.push(to);
        outs.set(address, to);
      }
      const path: Path = { from, to, kind, isBack: false, via: [], starts: 0, arrives: 0 };
      paths.push(path);
      leaving.get(from)!.push(path);
    }
  }

  const rows = arrange(items, paths, leaving);
  order(rows);
  spread(rows);
  straighten(rows, paths);
  join(items, paths);

  const turns = turnsBetween(rows, paths);
  const left = Math.min(...rows.flat().map((it) => it.x));
  const right = Math.max(...rows.flat().map((it) => it.x + it.width));
  // From the space above the first row, which only loops back to it need
  const heights = turns.map((inSpace, index) => {
    const count = settle(inSpace);
    const isNeeded = index > 0 && index < rows.length;
    return count > 0 ? Math.max(isNeeded ? SHORTEST : 0, ABOVE + (count - 1) * APART + UNDER) : isNeeded ? SHORTEST : 0;
  });
  const tops: number[] = [];
  let y = 0;
  for (const [index, row] of rows.entries()) {
    tops.push(y);
    y += heights[index];
    const tall = Math.max(0, ...row.map((it) => it.box?.height ?? 0));
    for (const { box, x } of row) if (box) Object.assign(box, { x: x - left, y });
    y += tall;
  }
  tops.push(y);
  y += heights[rows.length];

  const level = new Map<Path, number[]>();
  for (const [index, inSpace] of turns.entries()) {
    for (const { path, depth } of inSpace) level.set(path, [...(level.get(path) ?? []), tops[index] + ABOVE + depth * APART]);
  }
  const wires = paths.map((path): Wire => {
    const { from, to, kind, via, starts, arrives, isBack } = path;
    // Spaces were gone through from the top, and a line back up goes the other way.
    const heights = isBack ? level.get(path)!.reverse() : level.get(path)!;
    const xs = [starts, ...via.map(middle), arrives].map((x) => Math.round(x - left));
    const points = [{ x: xs[0], y: from.box!.y + from.box!.height }];
    for (const [index, y] of heights.entries()) {
      if (xs[index] !== xs[index + 1]) points.push({ x: xs[index], y }, { x: xs[index + 1], y });
    }
    points.push({ x: xs.at(-1)!, y: to.box!.y });
    return { kind, from: from.box!, to: to.box!, points };
  });
  for (const { box } of items) if (box) box.x = Math.round(box.x);
  return { boxes: items.map((it) => it.box!), wires, width: Math.ceil(right - left) + 1, height: y };
}

const middle = (it: Item) => it.x + it.width / 2;
const average = (values: number[]) => values.reduce((sum, value) => sum + value, 0) / values.length;
const apart = (one: Item, other: Item) => (one.box && other.box ? BETWEEN : BESIDE_LINE);

/** Give everything its row, and every long line a place in those it passes. */
function arrange(items: Item[], paths: Path[], leaving: Map<Item, Path[]>): Item[][] {
  // Whatever leads back to somewhere that led here goes up. The rest can then go down.
  const isOpen = new Map<Item, boolean>();
  const done: Item[] = [];
  const stack = [{ it: items[0], next: 0 }];
  isOpen.set(items[0], true);
  while (stack.length > 0) {
    const top = stack.at(-1)!;
    const path = leaving.get(top.it)?.[top.next++];
    if (!path) {
      isOpen.set(top.it, false);
      done.push(top.it);
      stack.pop();
    } else if (isOpen.get(path.to)) path.isBack = true;
    else if (!isOpen.has(path.to)) {
      isOpen.set(path.to, true);
      stack.push({ it: path.to, next: 0 });
    }
  }
  const inOrder = done.reverse();
  for (const it of inOrder) {
    for (const { to, isBack } of leaving.get(it) ?? []) if (!isBack) to.row = Math.max(to.row, it.row + 1);
  }

  const rows: Item[][] = [];
  const put = (it: Item) => (rows[it.row] ??= []).push(it);
  inOrder.forEach(put);
  for (const path of paths) {
    const { from, to, isBack } = path;
    const [top, bottom] = isBack ? [to.row, from.row] : [from.row + 1, to.row - 1];
    for (let row = top; row <= bottom; row++) {
      const it: Item = { row, x: 0, width: PASSING, box: null, above: [], below: [], beside: null };
      path.via.push(it);
      put(it);
    }
    const line = isBack ? path.via : [from, ...path.via, to];
    for (const [index, it] of line.slice(0, -1).entries()) {
      it.below.push(line[index + 1]);
      line[index + 1].above.push(it);
    }
    if (isBack) {
      path.via[0].beside = to;
      path.via.at(-1)!.beside = from;
      path.via.reverse();
    }
  }
  return rows;
}

/** How many lines cross between two rows. */
function crossings(row: Item[], next: Item[]): number {
  const at = new Map(next.map((it, index) => [it, index]));
  const ends = row.flatMap((it) => it.below.map((below) => at.get(below)!).sort((one, other) => one - other));
  let count = 0;
  for (const [index, end] of ends.entries()) for (let later = index + 1; later < ends.length; later++) if (ends[later] < end) count++;
  return count;
}

/** Put each row in the order that has the fewest lines crossing. */
function order(rows: Item[][]): void {
  const count = () => rows.slice(0, -1).reduce((sum, row, index) => sum + crossings(row, rows[index + 1]), 0);
  let best = count();
  let kept = rows.map((row) => [...row]);
  for (let time = 0; time < TIMES_ORDERED; time++) {
    const isDown = time % 2 === 0;
    for (let step = 0; step < rows.length; step++) {
      const row = rows[isDown ? step : rows.length - 1 - step];
      const near = new Map((rows[row[0].row + (isDown ? -1 : 1)] ?? []).map((it, index) => [it, index]));
      const wanted = new Map<Item, number>();
      for (const [index, it] of row.entries()) {
        const joined = (isDown ? it.above : it.below).map((other) => near.get(other)!);
        wanted.set(it, joined.length > 0 ? average(joined) : index);
      }
      // A loop is beside its block, and not in the way of what is under that.
      for (const it of row) if (it.beside) wanted.set(it, wanted.get(it.beside)! + 0.25);
      row.sort((one, other) => wanted.get(one)! - wanted.get(other)!);
    }
    const now = count();
    if (now >= best) continue;
    best = now;
    kept = rows.map((row) => [...row]);
  }
  for (const [index, row] of kept.entries()) rows[index] = row;
}

/** Move everything towards what it is joined to, without changing the order. */
function spread(rows: Item[][]): void {
  for (const row of rows) {
    let x = 0;
    for (const [index, it] of row.entries()) {
      it.x = x;
      x += it.width + (row[index + 1] ? apart(it, row[index + 1]) : 0);
    }
  }
  for (let time = 0; time < TIMES_MOVED; time++) {
    for (const row of time % 2 === 0 ? rows : [...rows].reverse()) {
      const wanted = row.map((it) => {
        const joined = [...it.above, ...it.below].flatMap((other) => Array<number>(!it.box && !other.box ? STRAIGHT : 1).fill(middle(other)));
        if (it.beside) joined.push(it.beside.x + it.beside.width + BESIDE_LINE + it.width / 2);
        return joined.length > 0 ? average(joined) - it.width / 2 : it.x;
      });
      // As near as can be without overlapping: once pushing to the right, once to the left, and halfway between.
      const fromLeft = [...wanted];
      for (let index = 1; index < row.length; index++) {
        const before = row[index - 1];
        fromLeft[index] = Math.max(wanted[index], fromLeft[index - 1] + before.width + apart(before, row[index]));
      }
      const fromRight = [...wanted];
      for (let index = row.length - 2; index >= 0; index--) {
        const it = row[index];
        fromRight[index] = Math.min(wanted[index], fromRight[index + 1] - it.width - apart(it, row[index + 1]));
      }
      for (const [index, it] of row.entries()) it.x = Math.round((fromLeft[index] + fromRight[index]) / 2);
    }
  }
}

/** Keep a long line in one place from row to row, where there is room. */
function straighten(rows: Item[][], paths: Path[]): void {
  const canBeAt = (it: Item, x: number) => {
    const row = rows[it.row];
    const index = row.indexOf(it);
    const [before, after] = [row[index - 1], row[index + 1]];
    return (!before || before.x + before.width + apart(before, it) <= x) && (!after || x + it.width + apart(it, after) <= after.x);
  };
  for (const { via } of paths) {
    for (let index = 1; index < via.length; index++) if (canBeAt(via[index], via[index - 1].x)) via[index].x = via[index - 1].x;
    for (let index = via.length - 2; index >= 0; index--) if (canBeAt(via[index], via[index + 1].x)) via[index].x = via[index + 1].x;
  }
}

/** Say where on its blocks each line starts and arrives, so that they don't cross there. */
function join(items: Item[], paths: Path[]): void {
  const spots = (it: Item, count: number, most: number) => {
    const gap = count > 1 ? Math.min(most, (it.width - 16) / (count - 1)) : 0;
    return Array.from({ length: count }, (_, index) => middle(it) + (index - (count - 1) / 2) * gap);
  };
  for (const it of items) {
    const starting = paths.filter(({ from }) => from === it);
    starting.sort((one, other) => middle(one.via[0] ?? one.to) - middle(other.via[0] ?? other.to));
    const starts = spots(it, starting.length, 2 * STARTS);
    starting.forEach((path, index) => (path.starts = starts[index]));
  }
  for (const it of items) {
    const arriving = paths.filter(({ to }) => to === it);
    const before = ({ via, starts }: Path) => (via.length > 0 ? middle(via.at(-1)!) : starts);
    arriving.sort((one, other) => before(one) - before(other));
    const arrives = spots(it, arriving.length, ARRIVES);
    arriving.forEach((path, index) => (path.arrives = arrives[index]));
  }
}

/** What goes through each space: the one above the first row, those between rows, and the one under the last. */
function turnsBetween(rows: Item[][], paths: Path[]): Turn[][] {
  const turns: Turn[][] = Array.from({ length: rows.length + 1 }, () => []);
  for (const path of paths) {
    const { from, via, isBack, starts, arrives } = path;
    const xs = [starts, ...via.map(middle), arrives];
    for (let index = 0; index + 1 < xs.length; index++) {
      const [x, next] = [xs[index], xs[index + 1]];
      // A line back up first goes down from its block, and at the end down to the other.
      const space = isBack ? from.row + 1 - index : from.row + 1 + index;
      const isFirst = index === 0;
      const isLast = index + 2 === xs.length;
      const high = isBack ? (isFirst ? [x, next] : isLast ? [] : [next]) : [x];
      const low = isBack ? (isFirst ? [] : isLast ? [x, next] : [x]) : [next];
      turns[space].push({ path, from: x, to: next, high, low, depth: 0 });
    }
  }
  return turns;
}

/** Give each line that goes sideways a height where no other is. Returns how many heights that takes. */
function settle(turns: Turn[]): number {
  const level = turns.filter(({ from, to }) => from !== to);
  const isNear = (one: number[], other: number[]) => one.some((x) => other.some((y) => Math.abs(x - y) < SAME));
  // Where one comes from above just where another goes on down, it has to turn first.
  const mustBeUnder = new Map(level.map((turn) => [turn, level.filter((other) => other !== turn && isNear(other.high, turn.low))]));
  const settled: Turn[] = [];
  const waiting = [...level].sort((one, other) => Math.min(one.from, one.to) - Math.min(other.from, other.to));
  while (waiting.length > 0) {
    const ready = waiting.findIndex((turn) => mustBeUnder.get(turn)!.every((other) => settled.includes(other)));
    const [turn] = waiting.splice(Math.max(ready, 0), 1);
    const [first, last] = [Math.min(turn.from, turn.to), Math.max(turn.from, turn.to)];
    const isInTheWay = (other: Turn) => Math.min(other.from, other.to) - SAME < last && first < Math.max(other.from, other.to) + SAME;
    turn.depth = Math.max(0, ...mustBeUnder.get(turn)!.filter((other) => settled.includes(other)).map((other) => other.depth + 1));
    while (settled.some((other) => other.depth === turn.depth && isInTheWay(other))) turn.depth++;
    settled.push(turn);
  }
  return Math.max(0, ...level.map((turn) => turn.depth + 1));
}
