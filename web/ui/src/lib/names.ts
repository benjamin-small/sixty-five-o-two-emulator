import type { Label, Note, Region } from "emu6502-wasm";
import { isAt, isSameBank } from "./notebook";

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

export const placeOf = ({ address, bank = null }: { address: number; bank?: number | null }): Place => ({ address, bank });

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
  /** Labels inside the program where something starts, lowest address first. */
  routines: Label[];
  variables: Label[];
  byAddress: Map<number, Label>;
  comments: Map<number, string>;
}

/**
 * Puts names to addresses, for one program: those it came with, and over them
 * what someone named and wrote themselves. On a cartridge with several banks,
 * an address can have a different name in each. Call `update` when the banks may
 * have changed; only names from those that are showing are used.
 */
export class Names {
  /** What the program came with. */
  #given: Label[];
  #own: Note[];
  /** Every name that counts. */
  #all: Label[];
  /** Several banks can use the same name. */
  #byName = new Map<string, Label[]>();
  #start: number;
  #end: number;
  #cartridge: Banked | null;
  #starts: (() => ArrayLike<number>) | null;
  /** Stays the same as names are given and taken away, until something else starts. */
  readonly launch: object;
  /** Whether any name is only true in some bank. */
  #hasBanks: boolean;
  #now!: Showing;
  /** What was worked out for the banks that showed before. */
  #known = new Map<string, Showing>();

  /**
   * Labels come lowest address first. The program is a whole `.prg` file, or
   * with a cartridge, a whole `.nes` file. `starts` says where routines start, for
   * programs without names of their own, so that a name doesn't count for what comes after.
   */
  constructor(
    labels: Label[],
    readonly program: Uint8Array,
    cartridge: Banked | null = null,
    starts: (() => ArrayLike<number>) | null = null,
    own: Note[] = [],
    launch: object = {},
  ) {
    this.#given = labels;
    this.#own = own;
    this.launch = launch;
    this.#cartridge = cartridge;
    this.#starts = labels.length === 0 ? starts : null;
    this.#start = cartridge ? CARTRIDGE : program[0] | (program[1] << 8);
    this.#end = cartridge ? 0x10000 : this.#start + program.length - 2;
    const named = own.filter(({ name }) => name);
    const stays = (label: Label) => !named.some((it) => isAt(it, placeOf(label)));
    this.#all = named.length === 0 ? labels : [...labels.filter(stays), ...named].sort((one, other) => one.address - other.address);
    this.#hasBanks = [...labels, ...own].some(({ bank }) => bank !== undefined);
    // The program's source still says the names that someone changed, so those lead there too.
    for (const label of [...this.#all, ...labels.filter((label) => !stays(label))]) {
      const name = label.name.toLowerCase();
      this.#byName.set(name, [...(this.#byName.get(name) ?? []), label]);
    }
    this.update();
  }

  /** The same program, with these names and comments of someone's own. */
  with(own: Note[]): Names {
    return new Names(this.#given, this.program, this.#cartridge, this.#starts, own, this.launch);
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
    const isIn = ({ address, bank }: Label) => bank === undefined || bank === banks[Math.floor((address - CARTRIDGE) / SMALLEST_WINDOW)];
    const labels = this.#all.filter(isIn);
    const showing = {
      banks: key,
      labels,
      // A line that someone named is still part of the routine that the program has there.
      routines: labels.filter((label) => this.inProgram(label.address) && (this.#starts !== null || !this.#own.includes(label as Note) || this.#given.some((it) => isAt(it, placeOf(label))))),
      // Someone can name code and variables anywhere.
      variables: labels.filter((label) => (this.#own.includes(label as Note) ? !label.code : !this.inProgram(label.address))),
      byAddress: new Map(labels.map((label) => [label.address, label])),
      comments: new Map(this.#own.filter((it) => it.comment && isIn(it)).map(({ address, comment }) => [address, comment])),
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
    return this.#now.byAddress.get(address)?.name ?? "";
  }

  /** What someone wrote about exactly this address, or nothing. */
  comment(address: number, bank: number | null = null): string {
    if (bank !== null) return this.#own.find((it) => it.comment && isAt(it, { address, bank }))?.comment ?? "";
    return this.#now.comments.get(address) ?? "";
  }

  /** Whether anyone wrote about anything. */
  get hasComments(): boolean {
    return this.#own.some(({ comment }) => comment);
  }

  /** Whether someone gave this address its name themselves. */
  isOwn(address: number): boolean {
    const label = this.#now.byAddress.get(address);
    return label !== undefined && this.#own.includes(label as Note);
  }

  /** What the program came with at a place, whatever someone calls it. */
  given(address: number, bank: number | null = null): Label | null {
    return this.#given.findLast((it) => isAt(it, { address, bank: bank ?? this.#cartridge?.bankAt(address) ?? null })) ?? null;
  }

  /** What else has a name, so that it can't be given to this place too. In another bank, it can. */
  taken(name: string, { address, bank }: Place): Place | null {
    const all = this.#byName.get(name.toLowerCase()) ?? [];
    const other = all.find((it) => it.address !== address && isSameBank(it.bank, bank));
    return other ? placeOf(other) : null;
  }

  /**
   * What the names say about the program as it is now: where routines start, other places with
   * code, and where data is.
   */
  known(): { code: number[]; places: number[]; data: number[] } {
    // Outside the program, code may be put where a variable was.
    const isHere = ({ address, bank }: Label) => this.inProgram(address) && this.isShowing({ address, bank: bank ?? null });
    const marked = (labels: Label[], code: boolean) => labels.filter((it) => it.code === code && isHere(it)).map(({ address }) => address);
    return { code: marked(this.#given, true), places: marked(this.#own, true), data: [...marked(this.#given, false), ...marked(this.#own, false)] };
  }

  /**
   * What is named here. An address can have several names, and then `name` says which, if it is one of them.
   */
  label(address: number, bank: number | null = null, name = ""): Label | null {
    const all = bank === null ? this.#now.labels : this.#all;
    const here = all.filter((it) => it.address === address && (bank === null || it.bank === undefined || it.bank === bank));
    const usual = this.at(address, bank);
    return here.find((it) => it.name === name) ?? here.find((it) => it.name === usual) ?? null;
  }

  /** The routines, tables and variables of the whole program, in all banks, lowest address first. */
  get everything(): readonly Label[] {
    return this.#all;
  }

  /** Whether something in view has exactly this name, with the same capitals. */
  has(name: string): boolean {
    return this.#byName.get(name.toLowerCase())?.some((it) => it.name === name && this.isShowing(placeOf(it))) ?? false;
  }

  /** Whether something with a name starts here, and it is code. */
  isRoutine(address: number): boolean {
    return this.#now.byAddress.get(address)?.code ?? false;
  }

  /** How many bytes what is named here is known to have. A routine counts as its first. */
  extent(address: number): number {
    return this.#now.byAddress.get(address)?.size ?? 1;
  }

  /** The variable or table that has this byte, if it has a name. */
  holding(address: number): Variable | null {
    // They are lowest first, and don't overlap by much.
    const label = this.#now.labels.findLast(
      (it) => it.address <= address && it.size !== undefined && address < it.address + it.size,
    );
    return label ? { address: label.address, name: label.name, size: label.size! } : null;
  }

  /** The address with this name, if it is showing. */
  find(name: string): number | null {
    const place = this.locate(name);
    return place && this.isShowing(place) ? place.address : null;
  }

  /**
   * The address with this name, and its bank if others have something else there.
   * If several banks use the name, the one that is showing counts. Or ask for the one in a certain bank.
   */
  locate(name: string, inBank: number | null = null): Place | null {
    const places = this.#byName.get(name.trim().toLowerCase())?.map(placeOf) ?? [];
    if (inBank !== null) return places.find(({ bank }) => bank === null || bank === inBank) ?? null;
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

  /** What the program keeps outside itself, and whatever else someone named that isn't code, lowest address first. */
  variables(): Variable[] {
    return this.#now.variables.map(({ address, name }) => ({ address, name, size: this.sizeOf(address) }));
  }

  /** How many bytes something has. If a program doesn't say, those up to the next name. */
  sizeOf(address: number): number {
    const { labels } = this.#now;
    const label = labels.find((it) => it.address === address);
    if (!label) return 1;
    if (label.size !== undefined) return label.size;
    if (this.#own.includes(label as Note)) return 1;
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
    const own = this.at(address);
    if (own && this.inProgram(address)) return own;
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
    const near = routines[low - 1];
    if (!near || this.#startAfter(near.address) <= address) return null;
    // That can be a line inside a routine, if the routine has a name as well.
    const real = this.#startBefore(address);
    const start = (real !== null && real < near.address && this.#now.byAddress.get(real)) || near;
    if (!this.#cartridge) return start.address;
    // What is in one bank has no part in another.
    const isFar = this.#cartridge.bankAt(address) !== this.#cartridge.bankAt(start.address);
    return isFar ? null : start.address;
  }

  /** Where the next routine starts, if that is known without names. */
  #startAfter(address: number): number {
    return Array.from(this.#starts?.() ?? []).find((it) => it > address) ?? Infinity;
  }

  /** Where the routine at an address starts, if that is known without names. */
  #startBefore(address: number): number | null {
    return Array.from(this.#starts?.() ?? []).findLast((it) => it <= address) ?? null;
  }

  /** The first and last address of the routine an address is in, up to the next one. */
  routineAt(address: number): { first: number; last: number } | null {
    const first = this.routineStart(address);
    if (first === null) return null;
    // Without names of its own, what someone named further on can be a line of the same one.
    const isKnown = this.#startBefore(first) === first;
    const next = (isKnown ? undefined : this.#now.routines.find((it) => it.address > first)?.address) ?? this.#end;
    return { first, last: Math.min(next, this.#startAfter(first), this.#windowEnd(first)) - 1 };
  }

  /** Where the bank that shows at an address stops showing. */
  #windowEnd(address: number): number {
    if (!this.#cartridge) return this.#end;
    const bank = this.#cartridge.bankAt(address);
    let end = address - (address % SMALLEST_WINDOW);
    do end += SMALLEST_WINDOW;
    while (end < this.#end && this.#cartridge.bankAt(end) === bank);
    return end;
  }

  inProgram(address: number): boolean {
    return this.#start <= address && address < this.#end;
  }
}
