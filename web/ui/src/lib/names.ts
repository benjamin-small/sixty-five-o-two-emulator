import type { Label, Region } from "emu6502-wasm";

/** Puts names to addresses, for one program. */
export class Names {
  #labels: Label[];
  #start: number;
  #end: number;

  /** Labels come lowest address first. The program is a whole `.prg` file. */
  constructor(labels: Label[], prg: Uint8Array) {
    this.#start = prg[0] | (prg[1] << 8);
    this.#end = this.#start + prg.length - 2;
    this.#labels = labels.filter((label) => this.#inProgram(label.address));
  }

  /** The routine an address is in, or else the area of memory. */
  whereIs(address: number, regions: Region[]): string {
    if (this.#inProgram(address)) {
      const routine = this.#labels.findLast((label) => label.address <= address);
      if (routine) return routine.name;
    }
    return regions.find((area) => area.start <= address && address <= area.end)?.name ?? "";
  }

  #inProgram(address: number): boolean {
    return this.#start <= address && address < this.#end;
  }
}
