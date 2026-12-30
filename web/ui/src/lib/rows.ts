/**
 * The height of one row, in pixels: `--row` in app.css. It depends on how large someone has
 * set their browser's text, and is more on a touch screen.
 */
export function rowHeight(): number {
  const style = getComputedStyle(document.documentElement);
  return parseFloat(style.getPropertyValue("--row")) * parseFloat(style.fontSize);
}

/** How many whole rows fit, but never fewer than a panel needs. */
export const rowsIn = (height: number, fewest: number) => Math.max(fewest, Math.floor(height / rowHeight()));
