import type { EnvelopeState } from "emu6502-wasm";
import { FALLS, RISES } from "./sid";

/** How a note rises and fades, as it is drawn. The loudest is at 0, and silence at `height`. */
export interface Curve {
  /** The line of an SVG path along all of it. */
  path: string;
  /** Where the note is now. */
  x: number;
  y: number;
}

const LOUDEST = 255;
/** From each of these levels, fading takes this many times as long for a step. */
const SLOWER = [[93, 2], [54, 4], [26, 8], [14, 16], [6, 30]] as const;

/** How long fading takes from one level to a lower one, in steps of the fastest part. */
function steps(from: number, to: number): number {
  let sum = 0;
  let [top, slowed]: [number, number] = [LOUDEST, 1];
  for (const [level, next] of [...SLOWER, [0, 0] as const]) {
    sum += slowed * Math.max(0, Math.min(from, top) - Math.max(to, level));
    [top, slowed] = [level, next];
  }
  return sum;
}
const ALL = steps(LOUDEST, 0);

/** Up to this many milliseconds, each is as wide as the next. After that they get narrower. */
const EVEN = 250;
/** Notes go from a 500th of a second to half a minute, so a long part is squeezed. Or a short one next to it would vanish. */
const squeeze = (ms: number) => (ms <= EVEN ? ms : EVEN * (1 + Math.log(ms / EVEN)));

/**
 * Draw how a note goes, from a voice's last two registers, and where it is. It rises, falls to
 * the level it holds, holds that for as long as the program likes, and fades when that lets go.
 *
 * A program can also let go before the note has fallen that far. The dot then leaves the
 * line, and comes down to where it joins the last part.
 */
export function drawEnvelope([riseAndFall, holdAndFade]: Uint8Array, { level, stage }: Pick<EnvelopeState, "level" | "stage">, width: number, height: number): Curve {
  const holdsAt = (holdAndFade >> 4) * 17;
  const wide = {
    rise: squeeze(RISES[riseAndFall >> 4]),
    // From the top to nothing. Only a part of each is on the line.
    fall: squeeze(FALLS[riseAndFall & 15]),
    fade: squeeze(FALLS[holdAndFade & 15]),
  };
  const falls = (from: number, to: number) => (wide.fall * steps(from, to)) / ALL;
  const fades = (from: number, to: number) => (wide.fade * steps(from, to)) / ALL;
  const held = wide.rise + falls(LOUDEST, holdsAt);
  // Long enough to be seen, and for a note that is let go of early to come down over it.
  const letGo = Math.max(held + 0.15 * (held + fades(holdsAt, 0)), wide.rise + fades(LOUDEST, holdsAt));
  const end = letGo + fades(holdsAt, 0);

  const across = (at: number) => (at / end) * width;
  const down = (level: number) => (1 - level / LOUDEST) * height;
  const point = (at: number, level: number) => `${across(at).toFixed(1)} ${down(level).toFixed(1)}`;
  const line = [point(0, 0), point(wide.rise, LOUDEST)];
  const bends = SLOWER.map(([level]) => level);
  for (const bend of bends) if (bend > holdsAt) line.push(point(wide.rise + falls(LOUDEST, bend), bend));
  line.push(point(held, holdsAt), point(letGo, holdsAt));
  for (const bend of bends) if (bend < holdsAt) line.push(point(letGo + fades(holdsAt, bend), bend));
  line.push(point(end, 0));

  const now =
    stage === "Attack" ? (wide.rise * level) / LOUDEST
    : stage === "Release" ? end - fades(level, 0)
    : wide.rise + falls(LOUDEST, level);
  return { path: `M${line.join("L")}`, x: across(Math.min(now, end)), y: down(level) };
}
