/** The speed slider's highest position, which is real time. */
export const SLIDER_MAX = 100;

/**
 * The cycles a second for a slider position. Each step multiplies the speed by
 * the same amount, so one cycle a second and a million both get room.
 */
export function speedAt(position: number, realTime: number): number {
  if (position >= SLIDER_MAX) return realTime;
  const exact = realTime ** (position / SLIDER_MAX);
  return Math.round(Number(exact.toPrecision(2)));
}

export function describeSpeed(speed: number, realTime: number): string {
  if (speed >= realTime) return "Real time";
  const cycles = speed.toLocaleString("en-US");
  return speed === 1 ? "1 cycle a second" : `${cycles} cycles a second`;
}
