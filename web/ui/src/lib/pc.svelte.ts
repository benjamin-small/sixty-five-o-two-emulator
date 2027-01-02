import type { Breakpoint, Condition, CpuState, DosFile, Hit, NewBreakpoint, Pc, Region, RunResult, Stopped } from "emu6502-wasm-pc";
import { type Chosen, clashing, isDosProgram, leftOut, sortOut } from "./dos-files";
import { Names } from "./names";
import { PcPanels } from "./panels-pc";
import { PcInput } from "./pc-input";
import { Runner, type Step } from "./runner.svelte";
import type { Store } from "./saves";
import { Sound } from "./sound.svelte";

/** What the PC's download has. The page fetches it once someone picks a DOS program. */
export type PcPackage = typeof import("emu6502-wasm-pc");

/** Fetch the PC, if it isn't here yet. */
export async function fetchPc(): Promise<PcPackage> {
  const api = await import("emu6502-wasm-pc");
  await api.default();
  return api;
}

/** A speed that the PC can have, by the computers that were about as fast. */
export interface Speed {
  name: string;
  /** How many instructions a second. */
  cycles: number;
}

export const SPEEDS: Speed[] = [
  { name: "1981, IBM PC", cycles: 300_000 },
  { name: "1984, IBM AT", cycles: 1_000_000 },
  { name: "1988, 386", cycles: 5_000_000 },
  { name: "1992, 486", cycles: 20_000_000 },
];
export const USUAL_SPEED = 20_000_000;

/** How many pictures the card makes in a second. */
const PICTURES = 70;
/** How many ticks to run at once. That takes about a thousandth of a second. */
const CHUNK = 50_000;

/** Why a PC paused by itself. */
export type PcStop = Stopped | { reason: "breakpoint"; hit: Hit };

/** What the panels show, as of the last time they looked. */
export interface PcLook {
  cpu: CpuState;
  /** Where the current instruction began. */
  at: number;
  /** What each part of memory is for. */
  areas: Region[];
  /** The processor when it last stopped before this, to see what changed. Null while running. */
  before: CpuState | null;
}

/** A program to run, and the files that it finds. */
export interface PcLaunch {
  /** What to call it. */
  title: string;
  /** Its id, if it comes with the page. */
  id?: string;
  program: { name: string; bytes: Uint8Array };
  files: { name: string; bytes: Uint8Array }[];
  /** What someone would type after its name. */
  typed?: string;
}

/** A PC on the page with a program and its files, and everything about how it is being run. */
export class PcMachine extends Runner<Pc, PcStop> {
  readonly steps: Step[] = ["instruction", "frame"];
  readonly speeds = SPEEDS;
  readonly api: PcPackage;
  readonly input: PcInput;
  readonly kind = "pc";
  readonly panels = new PcPanels(this);
  look: PcLook = $state.raw(null!);
  /** What the program calls its addresses. Nothing knows that yet, but each start has one of these. */
  names: Names = $state.raw(null!);
  /** The id of a program that comes with the page, or null for someone's own. */
  id: string | null = $state(null);
  /** The name of the file that runs. */
  name = $state("");
  /** What was typed after its name. */
  typed = $state("");
  /** What was left out of the files that someone chose, in words. */
  note = $state("");

  #store: Store | null;
  /** What was in each file that someone downloaded. */
  #taken = new Map<string, Uint8Array>();
  /** Whether it has the keys that were down at an earlier time. */
  #hasOldKeys = false;
  /** The processor each of the last two times it stopped, latest first. */
  #stops: [CpuState | null, CpuState | null] = [null, null];

  /** Throws an `Error` that says why, if the program can't run here. */
  constructor(api: PcPackage, launch: PcLaunch, time: () => number = () => performance.now(), store: Store | null = null, sound = new Sound()) {
    super(time, sound);
    this.api = api;
    this.#store = store;
    const computer = new api.Pc();
    this.computer = computer;
    this.input = new PcInput(
      { press: (key) => this.computer.press(key), release: (key) => this.computer.release(key) },
      () => this.pictureCycles,
    );
    try {
      computer.startsAt = timeHere();
      const { program, files } = launch;
      // Some programs read more of themselves while they run.
      for (const { name, bytes } of [program, ...files]) computer.addFile(name, bytes);
      this.#start(launch.title, program.name, launch.typed ?? "");
    } catch (error) {
      computer.free();
      throw error;
    }
    this.id = launch.id ?? null;
  }

  // What runs

  #start(title: string, name: string, typed: string): void {
    const file = this.computer.readFile(name);
    if (!file) throw new Error(`There is no ${name} any more`);
    if (this.api.is32Bit(file)) throw new Error("this program needs a 32-bit PC, and only 16-bit ones run here so far");
    this.computer.load(name, file, typed);
    // Only now that it is known to work.
    this.input.releaseAll();
    if (name !== this.name) this.panels.forget();
    this.title = title;
    this.name = name;
    this.typed = typed;
    this.setSpeed(this.#keptSpeed(), false);
    this.problem = "";
    this.lockedUp = false;
    this.stop = null;
    this.#stops = [null, null];
    this.names = new Names([], new Uint8Array(2));
    this.resume();
    this.lookNow();
  }

  /** Start from the beginning, with the files as they are now. */
  restart(): void {
    this.#attempt(() => this.#start(this.title, this.name, this.typed));
  }

  /** Start one of the files, with what someone would type after its name. Throws if it can't run. */
  run(name: string, typed = ""): void {
    const isSame = name === this.name;
    this.#start(isSame ? this.title : name, name, typed);
    if (!isSame) this.id = null;
  }

  /** The same, and if it can't run, what runs goes on. */
  tryToRun(name: string, typed = ""): void {
    this.#attempt(() => this.run(name, typed));
  }

  #attempt(start: () => void): void {
    try {
      start();
    } catch (error) {
      this.problem = `${this.title} can't start: ${error instanceof Error ? error.message : String(error)}.`;
    }
  }

  /** Free its memory. It can't be used after that. */
  free(): void {
    this.halt();
    this.computer.free();
  }

  // Speed

  /** Have it run this many instructions a second, and remember that for this program. */
  setSpeed(cycles: number, keep = true): void {
    this.speed = cycles;
    if (this.computer.cyclesPerSecond !== cycles) this.computer.cyclesPerSecond = cycles;
    if (!keep) return;
    try {
      this.#store?.setItem(this.#speedKey, String(cycles));
    } catch {
      // The browser may refuse. Then it is only for now.
    }
  }

  get #speedKey(): string {
    return `emu6502 speed ${this.name} ${this.computer.readFile(this.name)?.length ?? 0}`;
  }

  #keptSpeed(): number {
    try {
      const kept = Number(this.#store?.getItem(this.#speedKey));
      if (SPEEDS.some(({ cycles }) => cycles === kept)) return kept;
    } catch {
      // The browser won't say.
    }
    return USUAL_SPEED;
  }

  // How it ended

  /** Why it can't go on, in words, or nothing. */
  get ending(): string {
    const { stop } = this;
    if (!stop || stop.reason === "breakpoint") return "";
    if (stop.reason === "protected_mode") return `${this.title} is a 32-bit program, and only 16-bit ones run here so far.`;
    if (stop.reason !== "finished") return `${this.title} can't go on: ${stop.message}.`;
    if (stop.code === 0) return `${this.title} ended.`;
    return `${this.title} ended, with code ${stop.code}. Programs give a number other than 0 when something went wrong.`;
  }

  /** What it tried to use that isn't here. */
  get missing(): string[] {
    this.steady;
    return this.computer.missingHardware();
  }

  // Files

  get files(): DosFile[] {
    this.steady;
    return this.computer.files;
  }

  /** What programs deleted of what someone gave it. */
  get gone(): string[] {
    this.steady;
    return this.computer.goneFiles;
  }

  addFile(name: string, bytes: Uint8Array): void {
    this.computer.addFile(name, bytes);
    this.steady++;
  }

  /** Add files that someone chose, but none that would replace what a program saved. `note` says which. */
  async addFiles(chosen: Chosen[]): Promise<void> {
    const { files, others, clashes } = sortOut(chosen, this.api.dosName);
    const read = await Promise.all(files.map(async ({ name, file }) => ({ name, bytes: new Uint8Array(await file.arrayBuffer()) })));
    // Only now, as a program may have saved something while they were read.
    const { unsaved } = this;
    for (const { name, bytes } of read) if (!unsaved.includes(name)) this.addFile(name, bytes);
    const kept = unsaved.filter((name) => read.some((it) => it.name === name));
    const refused = kept.length > 0
      ? `Not added: ${kept.join(", ")}. A program here saved something new in ${kept.length > 1 ? "them" : "it"}, which yours would replace. Download that first.`
      : "";
    this.note = [refused, clashing(clashes), leftOut(others)].filter(Boolean).join(" ");
  }

  /** Someone has downloaded a file with this in it, so that won't be lost. */
  took(name: string, bytes: Uint8Array): void {
    this.#taken.set(name, bytes);
  }

  /** The files that a program made or changed, and that nobody has downloaded as they are now. */
  get unsaved(): string[] {
    const changed = this.files.filter((it) => it.is_changed && !this.#hasTaken(it));
    return changed.map(({ name }) => name);
  }

  #hasTaken({ name, length }: DosFile): boolean {
    const taken = this.#taken.get(name);
    if (taken?.length !== length) return false;
    const bytes = this.computer.readFile(name);
    return bytes !== undefined && taken.every((byte, index) => byte === bytes[index]);
  }

  canRun(file: DosFile): boolean {
    return isDosProgram(file.name);
  }

  // Keys

  /** The time in the PC, in ticks, for `input`. */
  get ticks(): number {
    return this.computer.ticks;
  }

  // Reasons to pause

  /** Every breakpoint, oldest first. To change one, set them all again. */
  get breakpoints(): Breakpoint[] {
    this.steady;
    return this.computer.breakpoints;
  }

  set breakpoints(list: Iterable<NewBreakpoint | number>) {
    this.computer.breakpoints = list;
    this.steady++;
  }

  /** Add one. It replaces any for the same thing at the same place. */
  addBreakpoint({ address, ...added }: NewBreakpoint): void {
    const first = added.first ?? address ?? 0;
    const it = { last: first, when: "run" as const, ...added, first };
    const all = this.computer.breakpoints;
    const at = all.findIndex((other) => isSame(other, it));
    this.breakpoints = at < 0 ? [...all, it] : all.with(at, it as Breakpoint);
  }

  /** What is at an address is always the same here, so no bank is showing. */
  bankAt(_address: number): null {
    return null;
  }

  /** Add or remove the breakpoint at a line of code. Returns whether it is there now. */
  toggleBreakpoint(address: number): boolean {
    const it = { first: address, last: address, when: "run" as const };
    const all = this.computer.breakpoints;
    const others = all.filter((other) => !isSame(other, it));
    const adding = others.length === all.length;
    this.breakpoints = adding ? [...all, it] : others;
    return adding;
  }

  /** Pause right before the program asks for something again, or no longer. Returns whether it will. */
  toggleRequest(interrupt: number, number: number | null): boolean {
    const it = { first: 0, last: 0, when: "asked" as const, interrupt, number };
    const all = this.computer.breakpoints;
    const old = all.find((other) => isSame(other, it));
    // One that is switched off comes back on.
    const adding = !old?.enabled;
    this.breakpoints = [...all.filter((other) => other !== old), ...(adding ? [it] : [])];
    return adding;
  }

  /** Read a condition such as `ax = 5`. Throws an `Error` that says what is wrong with it. */
  readCondition(text: string): Condition {
    try {
      // The library knows addresses, and the panels what someone can put before a colon.
      return this.api.parseCondition(text.replace(/\b([c-g]s|ss):([0-9a-f]+)/gi, (_, name: string, far: string) =>
        `${this.computer.register(name).toString(16)}:${far}`), undefined);
    } catch (error) {
      // The library's messages are parts of sentences.
      const { message } = error as Error;
      throw new Error(`${message[0].toUpperCase()}${message.slice(1)}.`);
    }
  }

  // Changing things

  /** Change a register or a flag by its name. Changing IP or CS carries on from there. */
  changeRegister(name: string, value: number): void {
    this.computer.setRegister(name, value);
    if (/^(cs|e?ip)$/i.test(name)) {
      this.lockedUp = false;
      this.stop = null;
    }
    if (!this.running) this.lookNow();
  }

  /** Carry on from another address, in the segment that it most likely runs in. A program that ended can run again. */
  jumpTo(address: number): void {
    this.computer.jumpTo(address, this.panels.segmentOf(address));
    this.lockedUp = false;
    this.stop = null;
    if (!this.running) this.lookNow();
  }

  /** Type something for the program, as fast as it can read. */
  type(text: string): void {
    this.computer.typeText(text);
    this.steady++;
  }

  /** Change a byte of memory. If the change can't be seen, returns why. */
  changeByte(address: number, value: number): string {
    this.computer.poke(address, value);
    if (!this.running) this.lookNow();
    const where = this.panels.addresses.write(address);
    return this.computer.peek(address) === value ? "" : `${where} can't change. It is ${this.panels.describeByte(address) || "nothing that a program can write to"}.`;
  }

  // The same from the panels, which pause so that you can see what you did.

  setRegister(name: string, value: number): void {
    this.changeRegister(name, value);
    this.pause();
  }

  setByte(address: number, value: number): void {
    this.problem = this.changeByte(address, value);
    this.pause();
  }

  // For `Runner`

  protected get chunk(): number {
    return CHUNK;
  }

  protected get pictureCycles(): number {
    return Math.ceil(this.computer.cyclesPerSecond / PICTURES);
  }

  protected stepFrame(): void {
    this.checkStop(this.computer.runFrame());
  }

  protected checkStop(result: RunResult): void {
    if (result.stop === "stopped") {
      this.halt();
      this.lockedUp = true;
      this.stop = this.computer.stopped;
    } else if (result.stop === "breakpoint") {
      this.halt();
      this.stop = { reason: "breakpoint", hit: result.hit! };
    } else if (result.stop === "arrived") this.halt();
  }

  protected takeLook(): void {
    const { computer } = this;
    const { cpu } = computer;
    if (!this.running) {
      // Changing something by hand takes no time, and shows as a change too.
      const [last, before] = this.#stops;
      this.#stops = [cpu, last && last.ticks !== cpu.ticks ? last : (before ?? last)];
    }
    this.look = { cpu, at: computer.currentInstruction(), areas: computer.regions(), before: this.running ? null : this.#stops[1] };
  }

  protected everyRefresh(): void {
    this.input.settle(this.ticks);
  }

  protected wentBack(): void {
    this.setSpeed(this.speed, false);
    this.input.goBack(this.ticks);
    this.#hasOldKeys = true;
  }

  /** Before running on for long, swap keys from the past for those held now. */
  protected beforeRunningOn(): void {
    if (!this.#hasOldKeys) return;
    this.input.match(this.computer.keyboard.held);
    this.#hasOldKeys = false;
  }
}

type Place = Pick<Breakpoint, "first" | "last" | "when"> & Partial<Pick<Breakpoint, "interrupt" | "number">>;

/** Whether two breakpoints wait for the same thing. */
const isSame = (one: Place, other: Place) =>
  one.when === other.when && (one.when === "asked"
    ? (one.interrupt ?? null) === (other.interrupt ?? null) && (one.number ?? null) === (other.number ?? null)
    : one.first === other.first && one.last === other.last);

/** The date and time where someone is, as the PC reads it. */
function timeHere(): string {
  const now = new Date();
  const two = (number: number) => String(number).padStart(2, "0");
  const date = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
  return `${date}T${two(now.getHours())}:${two(now.getMinutes())}:${two(now.getSeconds())}`;
}
