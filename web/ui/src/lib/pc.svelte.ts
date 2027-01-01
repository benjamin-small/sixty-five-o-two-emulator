import type { DosFile, Hit, Pc, RunResult, Stopped } from "emu6502-wasm-pc";
import { type Chosen, clashing, isDosProgram, leftOut, sortOut } from "./dos-files";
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
    this.title = title;
    this.name = name;
    this.typed = typed;
    this.setSpeed(this.#keptSpeed(), false);
    this.problem = "";
    this.lockedUp = false;
    this.stop = null;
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

  protected takeLook(): void {}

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

/** The date and time where someone is, as the PC reads it. */
function timeHere(): string {
  const now = new Date();
  const two = (number: number) => String(number).padStart(2, "0");
  const date = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
  return `${date}T${two(now.getHours())}:${two(now.getMinutes())}:${two(now.getSeconds())}`;
}
