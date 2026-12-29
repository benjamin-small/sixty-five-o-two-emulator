/** A wave as it is drawn. */
export interface Lined {
  levels: Uint8Array;
  /** How far into it the chip is now, or null if it doesn't come round again. */
  now: number | null;
}

/**
 * The part of a voice's coming levels to draw: `length` of them, from where the wave
 * next starts to climb. So a steady note stands still, however often it is drawn. It needs
 * more levels than it draws, to look for that in.
 */
export function lineUp(coming: Uint8Array, length: number): Lined {
  const lowest = coming.reduce((lowest, level) => Math.min(lowest, level), Infinity);
  const climbs = (from: number) =>
    coming.findIndex((level, at) => at >= from && at > 0 && level > lowest && coming[at - 1] === lowest);
  const start = climbs(1);
  if (start < 0 || start + length > coming.length) return { levels: coming.subarray(0, length), now: null };
  const next = climbs(start + 1);
  return { levels: coming.subarray(start, start + length), now: next < 0 ? null : next - start - start };
}

/** The line of an SVG path along some levels, each 1 wide. The highest level is at 0. */
export function outline(levels: Uint8Array, highest: number): string {
  let path = "";
  levels.forEach((level, at) => {
    if (at === 0) path = `M0 ${highest - level}`;
    else if (level !== levels[at - 1]) path += `H${at}V${highest - level}`;
  });
  return path && `${path}H${levels.length}`;
}
