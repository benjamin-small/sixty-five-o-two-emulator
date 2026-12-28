/** The height of one row, `--row` in app.css, in pixels. */
export const ROW = 24;

/** How many whole rows fit, but never fewer than a panel needs. */
export const rowsIn = (height: number, fewest: number) => Math.max(fewest, Math.floor(height / ROW));
