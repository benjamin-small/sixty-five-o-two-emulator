/** A byte as two hexadecimal digits. */
export const hex2 = (value: number) => value.toString(16).toUpperCase().padStart(2, "0");

/** An address as four hexadecimal digits. */
export const hex4 = (value: number) => value.toString(16).toUpperCase().padStart(4, "0");

/** What `parseHex` accepts, in words. */
export const hexRule = (digits: number) =>
  `Type a hexadecimal number up to ${"F".repeat(digits)}, using 0 to 9 and A to F.`;

/** Read a hexadecimal number of up to so many digits, or null if it isn't one. */
export function parseHex(typed: string, digits: number): number | null {
  const [, number] = /^(?:\$|0x)?([0-9a-f]+)$/i.exec(typed.trim()) ?? [];
  const value = number === undefined ? NaN : parseInt(number, 16);
  return value < 16 ** digits ? value : null;
}

/** `2A, which is 42 in decimal`, if that isn't clear without. */
export const decimal = (value: number): string => `${hex2(value)}${value > 9 ? `, which is ${value} in decimal` : ""}`;
