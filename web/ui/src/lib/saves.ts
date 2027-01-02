/** The parts of the browser's storage that this uses. */
export type Store = Pick<Storage, "getItem" | "setItem">;

/** The most a cartridge is allowed to leave here. None has more. */
const MOST_BYTES = 0x8000;

/**
 * Keeps what a cartridge's battery would. Each is under a number worked out from
 * its file, so it is found again whatever the file is called.
 */
export class Saves {
  constructor(readonly store: Store | null) {}

  load(file: Uint8Array): Uint8Array | null {
    try {
      const text = this.store?.getItem(keyOf(file));
      return text ? Uint8Array.from(atob(text), (character) => character.charCodeAt(0)) : null;
    } catch {
      // Whatever is there, it isn't ours, or the browser won't say.
      return null;
    }
  }

  /** Returns whether the browser took it. It may be full, or refuse. */
  keep(file: Uint8Array, memory: Uint8Array): boolean {
    if (!this.store || memory.length > MOST_BYTES) return false;
    try {
      this.store.setItem(keyOf(file), btoa(Array.from(memory, (byte) => String.fromCharCode(byte)).join("")));
      return true;
    } catch {
      return false;
    }
  }
}

function keyOf(file: Uint8Array): string {
  return `emu6502 saved memory ${numberOf(file)}`;
}

/**
 * What tells a file from others: how long it is, and a number worked out from its bytes. It is the
 * same for the same bytes, and different for any others, near enough.
 */
export function numberOf(file: Uint8Array): string {
  // This is FNV-1a, twice over with different starts.
  let [one, two] = [0x811c9dc5, 0x01234567];
  for (const byte of file) {
    one = Math.imul(one ^ byte, 0x01000193);
    two = Math.imul(two ^ byte, 0x01000193);
  }
  const hex = (value: number) => (value >>> 0).toString(16).padStart(8, "0");
  return `${file.length} ${hex(one)}${hex(two)}`;
}
