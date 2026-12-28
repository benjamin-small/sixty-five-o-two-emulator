import type { Label, Region } from "emu6502-wasm";

/** Puts names to addresses, for one program. */
export class Names {
  /** Labels inside the program, lowest address first. The rest are variables. */
  #routines: Label[];
  #byAddress = new Map<number, string>();
  #byName = new Map<string, number>();
  #start: number;
  #end: number;

  /** Labels come lowest address first. The program is a whole `.prg` file. */
  constructor(labels: Label[], prg: Uint8Array) {
    this.#start = prg[0] | (prg[1] << 8);
    this.#end = this.#start + prg.length - 2;
    this.#routines = labels.filter((label) => this.inProgram(label.address));
    for (const { address, name } of labels) {
      this.#byAddress.set(address, name);
      this.#byName.set(name.toLowerCase(), address);
    }
  }

  /** The name of exactly this address, or nothing. */
  at(address: number): string {
    return this.#byAddress.get(address) ?? "";
  }

  /** The address with this name. */
  find(name: string): number | null {
    return this.#byName.get(name.trim().toLowerCase()) ?? null;
  }

  /** Every name with its address, for reading conditions. */
  labels(): Label[] {
    return Array.from(this.#byAddress, ([address, name]) => ({ address, name }));
  }

  /** Every name there is, lowest address first. */
  all(): string[] {
    return [...this.#byAddress.values()];
  }

  /** The routine an address is in, or else the area of memory. */
  whereIs(address: number, regions: Region[]): string {
    const start = this.routineStart(address);
    if (start !== null) return this.at(start);
    return regions.find((area) => area.start <= address && address <= area.end)?.name ?? "";
  }

  /** Where the routine an address is in begins. */
  routineStart(address: number): number | null {
    if (!this.inProgram(address)) return null;
    // Find the last one that starts at or before the address.
    let [low, high] = [0, this.#routines.length];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (this.#routines[middle].address <= address) low = middle + 1;
      else high = middle;
    }
    return this.#routines[low - 1]?.address ?? null;
  }

  inProgram(address: number): boolean {
    return this.#start <= address && address < this.#end;
  }
}
