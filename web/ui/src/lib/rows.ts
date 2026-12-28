/** `--row` in app.css. */
const ROW_REM = 1.5;

/**
 * The height of one row, in pixels. It depends on how large someone has set
 * their browser's text.
 */
export const rowHeight = () => ROW_REM * parseFloat(getComputedStyle(document.documentElement).fontSize);

/** How many whole rows fit, but never fewer than a panel needs. */
export const rowsIn = (height: number, fewest: number) => Math.max(fewest, Math.floor(height / rowHeight()));
