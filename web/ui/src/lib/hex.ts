/** A byte as two hexadecimal digits. */
export const hex2 = (value: number) => value.toString(16).toUpperCase().padStart(2, "0");

/** An address as four hexadecimal digits. */
export const hex4 = (value: number) => value.toString(16).toUpperCase().padStart(4, "0");
