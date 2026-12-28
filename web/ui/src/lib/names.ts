import type { Label, Region } from "emu6502-wasm";

/** Without its size, no variable is thought to be longer than this. */
const MOST_BYTES = 0x100;

export interface Variable {
  address: number;
  name: string;
  size: number;
}

/** Puts names to addresses, for one program. */
export class Names {
  /** Labels inside the program, lowest address first. */
  #routines: Label[];
  #variables: Label[];
  #labels: Label[];
  #byAddress = new Map<number, string>();
  #byName = new Map<string, number>();
  #start: number;
  #end: number;

  /** Labels come lowest address first. The program is a whole `.prg` file. */
  constructor(labels: Label[], readonly program: Uint8Array) {
    this.#labels = labels;
    this.#start = program[0] | (program[1] << 8);
    this.#end = this.#start + program.length - 2;
    this.#routines = labels.filter((label) => this.inProgram(label.address));
    this.#variables = labels.filter((label) => !this.inProgram(label.address));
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

  /** Every name with its address, lowest first. */
  labels(): Label[] {
    return this.#labels;
  }

  /** Every name there is, lowest address first. */
  all(): string[] {
    return this.#labels.map(({ name }) => name);
  }

  /** What the program keeps outside itself, lowest address first. */
  variables(): Variable[] {
    return this.#variables.map(({ address, name }) => ({ address, name, size: this.sizeOf(address) }));
  }

  /** How many bytes something has. If nobody said, those up to the next name. */
  sizeOf(address: number): number {
    const label = this.#labels.find((it) => it.address === address);
    if (!label) return 1;
    if (label.size !== undefined) return label.size;
    const next = this.#labels.find((other) => other.address > address)?.address ?? Infinity;
    // If that is far off, this is the last of a group, and there is no telling.
    return next - address <= MOST_BYTES ? next - address : 1;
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
