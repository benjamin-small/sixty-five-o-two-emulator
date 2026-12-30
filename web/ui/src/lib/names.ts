import type { Label, Region } from "emu6502-wasm";

/** Without its size, no variable is thought to be longer than this. */
const MOST_BYTES = 0x100;
/** No board switches less than this at once. */
const SMALLEST_WINDOW = 0x2000;
/** Where a cartridge's program starts. */
const CARTRIDGE = 0x8000;

export interface Variable {
  address: number;
  name: string;
  size: number;
}

/** An address, and which bank it is in if that matters. */
export interface Place {
  address: number;
  bank: number | null;
}

const placeOf = ({ address, bank = null }: { address: number; bank?: number | null }): Place => ({ address, bank });

/** What `Names` needs of a machine whose memory can change places. */
export interface Banked {
  /** The bank showing at an address, if there are several. */
  bankAt(address: number): number | undefined;
  /** How many banks its program has, or 0 if it all fits at once. */
  count: number;
}

/** The names that are true while certain banks are showing. */
interface Showing {
  /** Which banks those are. */
  banks: string;
  labels: Label[];
  /** Labels inside the program, lowest address first. */
  routines: Label[];
  variables: Label[];
  byAddress: Map<number, string>;
}

/**
 * Puts names to addresses, for one program. On a cartridge with several banks,
 * an address can have a different name in each. Call `update` when the banks may
 * have changed; only names from those that are showing are used.
 */
export class Names {
  #all: Label[];
  /** Several banks can use the same name. */
  #byName = new Map<string, Label[]>();
  #start: number;
  #end: number;
  #cartridge: Banked | null;
  /** Whether any name is only true in some bank. */
  #hasBanks: boolean;
  #now!: Showing;
  /** What was worked out for the banks that showed before. */
  #known = new Map<string, Showing>();

  /**
   * Labels come lowest address first. The program is a whole `.prg` file, or
   * with a cartridge, a whole `.nes` file.
   */
  constructor(labels: Label[], readonly program: Uint8Array, cartridge: Banked | null = null) {
    this.#all = labels;
    this.#cartridge = cartridge;
    this.#start = cartridge ? CARTRIDGE : program[0] | (program[1] << 8);
    this.#end = cartridge ? 0x10000 : this.#start + program.length - 2;
    this.#hasBanks = labels.some(({ bank }) => bank !== undefined);
    for (const label of labels) {
      const name = label.name.toLowerCase();
      this.#byName.set(name, [...(this.#byName.get(name) ?? []), label]);
    }
    this.update();
  }

  /** Go by the banks that show now. Returns whether they changed. */
  update(): boolean {
    const banks: (number | undefined)[] = [];
    if (this.#cartridge) {
      for (let at = CARTRIDGE; at < 0x10000; at += SMALLEST_WINDOW) banks.push(this.#cartridge.bankAt(at));
    }
    const key = banks.join();
    if (this.#now?.banks === key) return false;
    // Without names that depend on them, there is nothing else to work out.
    if (this.#now && !this.#hasBanks) this.#now = { ...this.#now, banks: key };
    else this.#now = this.#known.get(key) ?? this.#showing(key, banks);
    return true;
  }

  #showing(key: string, banks: (number | undefined)[]): Showing {
    const labels = this.#all.filter(
      ({ address, bank }) => bank === undefined || bank === banks[Math.floor((address - CARTRIDGE) / SMALLEST_WINDOW)],
    );
    const showing = {
      banks: key,
      labels,
      routines: labels.filter(({ address }) => this.inProgram(address)),
      variables: labels.filter(({ address }) => !this.inProgram(address)),
      byAddress: new Map(labels.map(({ address, name }) => [address, name])),
    };
    this.#known.set(key, showing);
    return showing;
  }

  /** How many banks the program is divided into, or 0 if it isn't. */
  get bankCount(): number {
    return this.#cartridge?.count ?? 0;
  }

  /** Which banks these names are for. It changes whenever they do. */
  get banks(): string {
    return this.#now.banks;
  }

  /** The name of exactly this address, or nothing. It can be in a bank that isn't showing. */
  at(address: number, bank: number | null = null): string {
    if (bank !== null) {
      const label = this.#all.find((it) => it.address === address && (it.bank === undefined || it.bank === bank));
      return label?.name ?? "";
    }
    return this.#now.byAddress.get(address) ?? "";
  }

  /** The address with this name, if it is showing. */
  find(name: string): number | null {
    const place = this.locate(name);
    return place && this.isShowing(place) ? place.address : null;
  }

  /**
   * The address with this name, and its bank if others have something else there.
   * If several banks use the name, the one that is showing counts.
   */
  locate(name: string): Place | null {
    const places = this.#byName.get(name.trim().toLowerCase())?.map(placeOf) ?? [];
    return places.find((place) => this.isShowing(place)) ?? places[0] ?? null;
  }

  /** Whether the name here is only true in the bank that shows. */
  dependsOnBank(address: number): boolean {
    return this.#now.labels.some((label) => label.address === address && label.bank !== undefined);
  }

  /** Whether a place is where its address leads now. */
  isShowing({ address, bank }: Place): boolean {
    return bank === null || this.#cartridge?.bankAt(address) === bank;
  }

  /** Every name that is showing with its address, lowest first. */
  labels(): Label[] {
    return this.#now.labels;
  }

  /** Every name there is, in all banks, lowest address first. Each comes once. */
  all(): string[] {
    return [...new Set(this.#all.map(({ name }) => name))];
  }

  /** The same with each place, as banks can share a name. */
  places(): (Place & { name: string })[] {
    return this.#all.map((label) => ({ name: label.name, ...placeOf(label) }));
  }

  /** What the program keeps outside itself, lowest address first. */
  variables(): Variable[] {
    return this.#now.variables.map(({ address, name }) => ({ address, name, size: this.sizeOf(address) }));
  }

  /** How many bytes something has. If nobody said, those up to the next name. */
  sizeOf(address: number): number {
    const { labels } = this.#now;
    const label = labels.find((it) => it.address === address);
    if (!label) return 1;
    if (label.size !== undefined) return label.size;
    const next = labels.find((other) => other.address > address)?.address ?? Infinity;
    // If that is far off, this is the last of a group, and there is no telling.
    return next - address <= MOST_BYTES ? next - address : 1;
  }

  /** The routine an address is in, or else the area of memory. */
  whereIs(address: number, regions: Region[]): string {
    const start = this.routineStart(address);
    if (start !== null) return this.at(start);
    const area = regions.find((area) => area.start <= address && address <= area.end)?.name ?? "";
    const bank = this.#cartridge?.bankAt(address);
    return bank === undefined ? area : `${area}, bank ${bank}`;
  }

  /** An address by how far into its routine it is: `pull+6`. Or nothing, if it isn't in one. */
  offset(address: number): string {
    const start = this.routineStart(address);
    if (start === null) return "";
    return start === address ? this.at(start) : `${this.at(start)}+${(address - start).toString(16).toUpperCase()}`;
  }

  /** Where the routine an address is in begins. */
  routineStart(address: number): number | null {
    if (!this.inProgram(address)) return null;
    const { routines } = this.#now;
    // Find the last one that starts at or before the address.
    let [low, high] = [0, routines.length];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (routines[middle].address <= address) low = middle + 1;
      else high = middle;
    }
    const start = routines[low - 1];
    if (!start || !this.#cartridge) return start?.address ?? null;
    // What is in one bank has no part in another.
    const isFar = this.#cartridge.bankAt(address) !== this.#cartridge.bankAt(start.address);
    return isFar ? null : start.address;
  }

  inProgram(address: number): boolean {
    return this.#start <= address && address < this.#end;
  }
}
