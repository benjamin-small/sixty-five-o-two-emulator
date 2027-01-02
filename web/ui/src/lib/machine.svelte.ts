import type {
  BoardState, Breakpoint, BusCycle, CpuState, FlagsState, Hit, NewBreakpoint, Note, Program, RomFiles, RunResult,
} from "emu6502-wasm";
import { type Ahead, C64, checkName, Nes, programs, readNotes, writeNotes } from "emu6502-wasm";
import { isSame, type Range, type When } from "./breakpoints";
import { cyclesLeft, describe, nameOf, type Computer, type ComputerName } from "./computers";
import { Glow } from "./glow";
import { hex4 } from "./hex";
import { Input, type Mode } from "./input";
import { START } from "./listing";
import { Names, type Place } from "./names";
import { inOrder, isAt, isSameBank, Notebook, placeName, sentence } from "./notebook";
import { Panels6502 } from "./panels-6502";
import { Profile } from "./profile";
import { Runner } from "./runner.svelte";
import { Saves, type Store } from "./saves";
import { Sound } from "./sound.svelte";

/**
 * How often to look at which routine is running. The odd number keeps it out
 * of step with the lines of the screen, or it would favor some routines.
 */
const SAMPLE = 487;
/** Slower than this, the glow fades by what has run and not by the time. */
const SLOW = 1000;
/**
 * The bundled games prepare their graphics, then wait for you to get ready.
 * Skip that, so that the page opens on something moving.
 */
const HEAD_START_SECONDS = 1.9;
/** How much a step dims what earlier ones touched. */
const STEP_FADE_MS = 80;
/** How often to look whether a cartridge has something new to keep. */
const KEEP_MS = 1000;

const NOT_PROGRAMS: Record<string, string> = {
  d64: "a disk image", g64: "a disk image", d71: "a disk image", d81: "a disk image",
  t64: "a tape image", tap: "a tape image", crt: "a C64 cartridge", zip: "a zip archive",
  fds: "a disk image", unf: "another kind of cartridge file", unif: "another kind of cartridge file",
};

export type RomName = keyof RomFiles;
export type RegisterName = "a" | "x" | "y" | "sp" | "pc";

/** What the panels show, as of the last time they looked. */
export interface Look {
  cpu: CpuState;
  /** Where the current instruction began. */
  at: number;
  /** That instruction, as assembly. */
  instruction: string;
  /** The routine or area of memory it is in. */
  where: string;
  last: BusCycle | undefined;
  /** The processor when it last stopped before this, to see what changed. Null while running. */
  before: CpuState | null;
}

/** Why the machine paused by itself. */
export type Stop =
  | { reason: "jammed"; /** The instruction it is at. */ address: number }
  | { reason: "breakpoint"; address: number; /** What that waited for. */ when: When; hit: Hit };

/** What to run, so that it can be started again with other ROMs. */
interface Launch {
  title: string;
  mode: Mode;
  computer: ComputerName;
  program: Program | null;
  /** A whole `.prg` or `.nes` file. */
  file: Uint8Array | null;
  /** Whether it is for a lesson, which starts with nothing saved and leaves alone what someone has. */
  isForLesson?: true;
}

/** The C64 or NES on the page, and everything about how it is being run. */
export class Machine extends Runner<Computer, Stop> {
  program: Program | null = $state.raw(null);
  mode: Mode = $state("joystick");
  look: Look = $state.raw(null!);
  /** The names of the ROM files people have supplied. */
  romNames: Partial<Record<RomName, string>> = $state.raw({});
  /** The C64 can't start with some of those yet, so it isn't using them. */
  romsWaiting = $state(false);
  /**
   * A bank that someone is looking at, in place of the one the program chose.
   * The program gets its own back before it goes on.
   */
  lookingAt: number | null = $state(null);
  /** Whether the browser keeps this cartridge's saved memory. Null if it has none. */
  keepsMemory: boolean | null = $state(null);

  readonly input: Input;
  readonly glow = new Glow();
  /** The same for every single byte. */
  readonly heat = new Glow(0x10000);
  readonly profile = new Profile();
  readonly panels = new Panels6502(this);
  /** What the current program calls its addresses, and what someone does. */
  names: Names = $state.raw(null!);
  /** What someone named and wrote about it themselves, lowest address first. */
  notes: Note[] = $state.raw([]);
  /** Whether the browser keeps those. */
  keepsNotes = $state(true);

  #launch!: Launch;
  #roms: Partial<RomFiles> = {};
  #waiting: Partial<RomFiles> = {};
  /** It went back, so the keys that are down are the ones from then. */
  #hasOldKeys = false;
  /** How the program had set up its cartridge, while someone looks at another bank. */
  #boardBefore: BoardState | null = null;
  #saves: Saves;
  #notebook: Notebook;
  /** Where routines start, when that was last worked out, and for which computer. */
  #starts: { at: number; of: Computer | null; list: ArrayLike<number> } = { at: 0, of: null, list: [] };
  /** What the browser keeps of the cartridge's memory. */
  #saved: Uint8Array | null = null;
  #keptAt = 0;
  /** The banks that showed when code was last marked by name. */
  #markedFor = "";
  /** The processor each of the last two times it stopped, latest first. */
  #stops: [CpuState | null, CpuState | null] = [null, null];
  /** Code that was known before any names. */
  #knownCode: Uint16Array | number[] = [];

  constructor(time: () => number = () => performance.now(), store: Store | null = null, sound = new Sound()) {
    super(time, sound);
    this.#saves = new Saves(store);
    this.#notebook = new Notebook(store);
    this.input = new Input({
      joystick: (joystick2) => this.c64.change({ joystick2 }),
      press: (key) => this.c64.press(key),
      release: (key) => this.c64.release(key),
      controller: (buttons) => this.nes?.change({ controller1: { buttons } }),
    });
    this.start(programs()[0]);
    this.speed = this.realTime;
  }

  /** The C64, for what only it has. Ask `is` first if it may be an NES. */
  get c64(): C64 {
    if (!(this.computer instanceof C64)) throw new Error("An NES is running, not a C64.");
    return this.computer;
  }

  /** The NES, for what only it has, or null while a C64 is running. */
  get nes(): Nes | null {
    return this.computer instanceof Nes ? this.computer : null;
  }

  /** Which computer is running. */
  is(name: ComputerName): boolean {
    return nameOf(this.computer) === name;
  }

  get kind(): ComputerName {
    return nameOf(this.computer);
  }

  // What runs

  /** Run a bundled program. */
  start(program: Program): void {
    this.#begin({ title: program.name, mode: program.controls, computer: program.computer, program, file: program.file });
  }

  /**
   * Start a bundled program for a lesson: at real speed, with no breakpoints, and with an empty
   * battery if it has one. What someone saved stays as it is, whatever happens here.
   */
  startForLesson(program: Program, isPaused: boolean): void {
    const { name, controls, computer, file } = program;
    this.#begin({ title: name, mode: controls, computer, program, file, isForLesson: true });
    this.speed = this.realTime;
    if (isPaused) this.pause();
  }

  /** Start the computer as if it had just been switched on. */
  startAtPrompt(): void {
    this.#begin({ title: "C64 prompt", mode: "keyboard", computer: "c64", program: null, file: null });
  }

  /** Start the current program from the beginning. */
  restart(): void {
    this.#begin(this.#launch);
  }

  /** Run someone's own `.prg` or `.nes` file. If it can't be, the current one goes on. */
  async openFile(file: File): Promise<boolean> {
    const extension = file.name.split(".").pop()?.toLowerCase() ?? "";
    const kind = NOT_PROGRAMS[extension];
    if (kind) {
      this.problem = `${file.name} is ${kind}, which can't be loaded yet. Choose a .prg or .nes file.`;
      return false;
    }
    // Any bytes look like a C64 program, so go by the name.
    if (extension !== "prg" && extension !== "nes") {
      this.problem = `${file.name} isn't a C64 program or an NES cartridge. Choose a .prg or .nes file.`;
      return false;
    }
    const isNes = extension === "nes";
    return this.#attempt(file, (bytes) =>
      this.#begin({
        title: file.name,
        mode: isNes ? "controller" : "joystick",
        computer: isNes ? "nes" : "c64",
        program: null,
        file: bytes,
      }),
    );
  }

  /**
   * Swap one of the ROMs for someone's own, and start again. A KERNAL and its
   * BASIC may only work together, so if the C64 can't start with this one yet,
   * keep it until the others come and carry on as before.
   */
  async useRom(name: RomName, file: File): Promise<boolean> {
    return this.#attempt(file, (bytes) => {
      const waiting = { ...this.#waiting, [name]: bytes };
      const roms = { ...this.#roms, ...waiting };
      const trial = new C64(roms);
      const starts = trial.waitForPrompt();
      trial.free();
      if (starts) this.#begin(this.#launch, roms);
      this.#waiting = starts ? {} : waiting;
      this.romsWaiting = !starts;
      this.romNames = { ...this.romNames, [name]: file.name };
      this.problem = "";
    });
  }

  useBundledRoms(): void {
    this.#begin(this.#launch, {});
    this.#waiting = {};
    this.romsWaiting = false;
    this.romNames = {};
  }

  async #attempt(file: File, use: (bytes: Uint8Array) => void): Promise<boolean> {
    try {
      use(new Uint8Array(await file.arrayBuffer()));
      return true;
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      this.problem = `${file.name} can't be used: ${reason}.`;
      return false;
    }
  }

  /** Nothing changes until the new machine is known to work. */
  #begin(launch: Launch, roms = this.#roms): void {
    const { computer, saved } = launch.computer === "nes" ? this.#insert(launch) : this.#switchOn(launch, roms);
    if (launch.program) computer.run(HEAD_START_SECONDS * computer.cyclesPerSecond);

    if (this.computer) {
      this.keepMemory();
      this.input.releaseAll();
      if (launch === this.#launch) {
        computer.breakpoints = this.computer.breakpoints;
        this.computer.muted.forEach((muted, voice) => computer.mute(voice, muted));
      }
      if (this.speed >= this.realTime) this.speed = computer.cyclesPerSecond;
      // The browser may keep the old one for a while, and these are large.
      this.computer.mostCopies = 0;
    }
    this.#hasOldKeys = false;
    this.#boardBefore = null;
    this.#stops = [null, null];
    this.lookingAt = null;
    this.computer = computer;
    this.voices = computer.voices;
    this.#launch = launch;
    this.#roms = roms;
    this.#saved = saved;
    this.keepsMemory = this.nes?.savedMemory() && !launch.isForLesson ? this.#saves.store !== null : null;
    this.#knownCode = computer.knownCode;
    this.notes = this.#notebook.load(launch.file);
    this.keepsNotes = this.#notebook.keeps(launch.file);
    this.names = this.#namesFor(launch, computer).with(this.notes);
    this.#markCode();
    this.program = launch.program;
    this.title = launch.title;
    this.setMode(launch.mode);
    this.problem = "";
    this.lockedUp = false;
    this.stop = null;
    this.goal = null;
    this.glow.clear();
    this.heat.clear();
    this.profile.clear();
    this.profile.halfLife = computer.cyclesPerSecond;
    computer.clearCounts();
    this.resume();
    this.lookNow();
  }

  #switchOn({ file }: Launch, roms: Partial<RomFiles>) {
    const computer = new C64(roms);
    if (file) computer.loadProgram(file);
    else computer.waitForPrompt();
    return { computer, saved: null };
  }

  #insert(launch: Launch) {
    const { file, isForLesson } = launch;
    const computer = new Nes(file!);
    // What was saved last can be newer than what the browser has. The same
    // cartridge may have been read from a disk again, so go by what is in it.
    const isRunning = this.nes && hasSameBytes(this.#launch.file!, file!);
    // A lesson has a battery of its own, for as long as it isn't set up again.
    const goesOn = isRunning && (isForLesson ? launch === this.#launch : !this.#launch.isForLesson);
    const latest = goesOn ? this.nes!.savedMemory() : undefined;
    const saved = latest || isForLesson ? null : this.#saves.load(file!);
    if (latest ?? saved) computer.restoreMemory((latest ?? saved)!);
    return { computer, saved };
  }

  #namesFor({ program, file }: Launch, computer: Computer): Names {
    const labels = program?.labels ?? [];
    if (!(computer instanceof Nes)) return new Names(labels, file ?? new Uint8Array(2), null, () => this.#routineStarts());
    const { size } = computer.programWindows().at(-1)!;
    const count = computer.bankAt(0xffff) === undefined ? 0 : computer.chipSizes.ProgramRom / size;
    return new Names(labels, file!, { count, bankAt: (address) => computer.bankAt(address) }, () => this.#routineStarts());
  }

  /** Go by the names for what is showing now. */
  #markCode(): void {
    const { code, places, data } = this.names.known();
    this.computer.knownCode = [...this.#knownCode, ...code];
    this.computer.knownPlaces = places;
    this.computer.knownData = data;
    this.#markedFor = this.names.banks;
  }

  /** Where routines start, for a program without names. Worked out as often as the page shows what is where. */
  #routineStarts(): ArrayLike<number> {
    const { computer, steady } = this;
    if (this.#starts.of !== computer || this.#starts.at !== steady) {
      computer.findCode();
      this.#starts = { at: steady, of: computer, list: computer.routines() };
    }
    return this.#starts.list;
  }

  // Names and comments

  /**
   * Name a place and write about it, in place of what someone did there before. Empty ones take
   * that away, and the program has its own name back. Throws an `Error` for a name that can't be used.
   */
  write(place: Place, { name, comment }: { name: string; comment: string }): void {
    const { address, bank } = place;
    const given = this.names.given(address, bank);
    const wanted = name.trim() === given?.name ? "" : name.trim();
    if (wanted) {
      const problem = checkName(wanted);
      if (problem) throw new Error(sentence(problem));
      const taken = this.names.taken(wanted, place);
      if (taken) throw new Error(`'${wanted}' is already the name of ${placeName(taken)}.`);
    }
    const note: Note = { address, ...(bank === null ? {} : { bank }), name: wanted, comment: comment.replace(/\s+/g, " ").trim() };
    this.setNotes([...this.notes.filter((it) => !isAt(it, place)), this.#withKind(note)]);
  }

  /** What someone said about a place, or nothing yet. */
  noteAt(place: Place): { name: string; comment: string } {
    const { name = "", comment = "" } = this.notes.find((it) => isAt(it, place)) ?? {};
    return { name, comment };
  }

  /** The text of a file with all of them, for `addNotes` or `emu6502 debug --names`. */
  notesFile(): string {
    return `; Names and comments for ${this.title.replace(/\s+/g, " ")}\n${writeNotes(this.notes)}`;
  }

  /**
   * Add what is in such a file. It counts for more than what is there. Returns how many there
   * were, or throws an `Error` that says what is wrong with it, and then nothing changes.
   */
  addNotes(text: string): { names: number; comments: number } {
    let read: Note[];
    try {
      read = readNotes(text);
    } catch (error) {
      throw new Error(sentence((error as Error).message));
    }
    let notes = this.notes;
    const program = this.names.with([]);
    for (const it of read) {
      const place = { address: it.address, bank: it.bank ?? null };
      const before = notes.find((old) => isAt(old, place));
      const taken = it.name ? program.taken(it.name, place) : null;
      if (taken) throw new Error(`'${it.name}' is already the program's name for ${placeName(taken)}, and this file has it for ${placeName(place)}.`);
      const isGiven = program.given(place.address, place.bank)?.name === it.name;
      const named = it.name ? this.#withKind({ ...it, name: isGiven ? "" : it.name }) : { ...(before ?? it) };
      const isOld = (old: Note) => old.name.toLowerCase() === it.name.toLowerCase() && isSameBank(old.bank, it.bank);
      const others = notes.filter((old) => old !== before).map((old) => (it.name && isOld(old) ? { ...old, name: "" } : old));
      notes = [...others, { ...named, comment: it.comment || (before?.comment ?? "") }];
    }
    this.setNotes(notes);
    return { names: read.filter(({ name }) => name).length, comments: read.filter(({ comment }) => comment).length };
  }

  /** Take what is kept under a key, as another of the browser's tabs may have changed it, or with null, all there is. */
  takeNotes(key: string | null): void {
    if (key !== null && key !== this.#notebook.keyOf(this.#launch.file)) return;
    this.notes = this.#notebook.load(this.#launch.file);
    this.#useNotes();
  }

  /** Have exactly these, and keep them. */
  setNotes(notes: Note[]): void {
    this.notes = inOrder(notes);
    this.keepsNotes = this.#notebook.keep(this.#launch.file, this.notes);
    this.#useNotes();
  }

  #useNotes(): void {
    this.names = this.names.with(this.notes);
    this.#markCode();
    this.steady++;
  }

  /** Say what is at a place, if its note doesn't: what the program does, or else whether it is code. */
  #withKind(note: Note): Note {
    const { address, name, code, size, comment } = note;
    const bank = note.bank ?? null;
    const place = { address, ...(bank === null ? {} : { bank }) };
    if (!name) return { ...place, name, comment };
    if (code !== undefined || size !== undefined) return note;
    const before = this.notes.find((it) => it.name && isAt(it, { address, bank })) ?? this.names.given(address, bank);
    const isCode = this.names.isShowing({ address, bank }) && this.computer.findCode()[address] === START;
    const kind = before ? { code: before.code, size: before.size } : { code: isCode || undefined, size: undefined };
    return { ...place, name, ...(kind.code === undefined ? {} : { code: kind.code }), ...(kind.size === undefined ? {} : { size: kind.size }), comment };
  }

  /**
   * Press the computer's own reset button. On a C64 that leads to its prompt, and
   * on an NES the game starts over.
   */
  pressReset(): void {
    this.input.releaseAll();
    this.beforeRunning();
    this.hush();
    this.computer.reset();
    if (this.is("c64")) this.setMode("keyboard");
    this.lockedUp = false;
    this.stop = null;
    this.goal = null;
    this.lookNow();
  }

  setMode(mode: Mode): void {
    this.input.setMode(mode);
    this.mode = mode;
  }

  // Cartridges

  /** The bank at an address that can show others too, or null. */
  bankAt(address: number): number | null {
    const window = this.nes?.programWindows().find(({ start, size }) => start <= address && address < start + size);
    if (!window || window.fixed || window.chip !== "ProgramRom") return null;
    return this.computer.bankAt(address) ?? null;
  }

  /**
   * Pause and put a bank of the program where it can be seen, for looking at. The
   * program never knows. Returns its first address, or null if it can't be.
   */
  lookAtBank(bank: number): number | null {
    const { nes } = this;
    if (!nes) return null;
    this.beforeRunning();
    const shown = nes.programWindows().find((it) => it.chip === "ProgramRom" && it.bank === bank);
    if (shown) return shown.start;
    this.halt();
    const before = nes.board;
    const at = nes.showBank(bank) ?? null;
    if (at !== null) {
      this.#boardBefore = before;
      this.lookingAt = bank;
    }
    this.lookNow();
    return at;
  }

  /** Give the program back the bank it chose, before it goes on or anyone looks away. */
  protected beforeRunning(): void {
    if (!this.#boardBefore) return;
    this.nes?.change({ cartridge: { board: this.#boardBefore } });
    this.#boardBefore = null;
    this.lookingAt = null;
  }

  /** Find something out with the banks the program chose, even while someone looks at another. */
  asItRuns<T>(look: () => T): T {
    const { nes } = this;
    if (!nes || !this.#boardBefore) return look();
    const shown = nes.board;
    const use = (board: typeof shown) => {
      nes.change({ cartridge: { board } });
      this.names.update();
      this.#markCode();
    };
    use(this.#boardBefore);
    try {
      return look();
    } finally {
      use(shown);
    }
  }

  /** What the next instruction will do when it runs. */
  lookAhead(): Ahead {
    return this.asItRuns(() => this.computer.lookAhead());
  }

  /** Stop looking at another bank. */
  lookAway(): void {
    this.beforeRunning();
    this.lookNow();
  }

  /** Have the browser keep what the cartridge's battery would, if that is new. */
  keepMemory(): void {
    const memory = this.#launch.isForLesson ? undefined : this.nes?.savedMemory();
    if (!memory || this.#saved?.every((byte, index) => byte === memory[index])) return;
    this.keepsMemory = this.#saves.keep(this.#launch.file!, memory);
    if (this.keepsMemory) this.#saved = memory;
  }

  /** Before running on for long, swap keys from the past for those held now. */
  protected beforeRunningOn(): void {
    if (!this.#hasOldKeys) return;
    const ways = { up: false, down: false, left: false, right: false };
    if (this.computer instanceof Nes) {
      this.computer.change({ controller1: { buttons: { ...ways, a: false, b: false, select: false, start: false } } });
    } else {
      this.computer.releaseAllKeys();
      this.computer.change({ joystick2: { ...ways, fire: false } });
    }
    this.input.pressAgain();
    this.#hasOldKeys = false;
  }

  /** Light what ran just before now, the last instruction brightest. */
  #glowAgain(): void {
    const recent = this.computer.recentCycles(256);
    const last = recent.findLastIndex(({ is_opcode_fetch }) => is_opcode_fetch);
    for (const glow of [this.glow, this.heat]) {
      glow.clear();
      glow.light(countsOf(recent.slice(0, last)));
      glow.fade(STEP_FADE_MS);
      glow.light(countsOf(recent.slice(last)));
    }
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
    this.happened();
  }

  /** Add one. It replaces any for the same thing at the same place. */
  addBreakpoint({ address, ...added }: NewBreakpoint): void {
    const first = added.first ?? address!;
    const it = { last: first, when: "run" as When, ...added, first };
    const all = this.computer.breakpoints;
    const at = all.findIndex((other) => isSame(other, it));
    this.breakpoints = at < 0 ? [...all, it] : all.with(at, it as Breakpoint);
  }

  /**
   * Add or remove a breakpoint: the one at a line of code, if all it gets is an
   * address. Returns whether it is there now.
   */
  toggleBreakpoint(place: number | (Range & { when: When })): boolean {
    const it =
      typeof place === "number" ? { first: place, last: place, when: "run" as When, bank: this.bankAt(place) } : place;
    const all = this.computer.breakpoints;
    const others = all.filter((other) => !isSame(other, it));
    const adding = others.length === all.length;
    this.breakpoints = adding ? [...all, it] : others;
    return adding;
  }

  // Changing things

  /** Change a register. Changing PC starts a new instruction there. */
  changeRegister(name: RegisterName, value: number): void {
    if (name === "pc") {
      this.computer.jumpTo(value);
      this.lockedUp = false;
      this.stop = null;
    } else {
      this.computer.change({ cpu: { [name]: value } });
    }
    this.#showChange();
  }

  changeFlag(flag: keyof FlagsState, value: boolean): void {
    this.computer.change({ cpu: { flags: { [flag]: value } } });
    this.#showChange();
  }

  /** Change a byte of memory. If the change can't be seen, returns why. */
  changeByte(address: number, value: number): string {
    this.computer.poke(address, value);
    this.#showChange();
    if (this.computer.peek(address) === value) return "";
    const area = this.#areaOf(address);
    if (!area || area.startsWith("Nothing")) return `Nothing answers at ${hex4(address)}, so there is nothing to change.`;
    if (area.endsWith("switched off")) return `The program has switched the memory at ${hex4(address)} off, so there is nothing to change.`;
    return area.endsWith("ROM")
      ? `${hex4(address)} shows the ${area}, which can't change. The RAM underneath now has your value.`
      : `${hex4(address)} belongs to the ${area.toLowerCase()}, which doesn't read back what is put there.`;
  }

  #areaOf(address: number): string | undefined {
    return this.computer.regions().find(({ start, end }) => start <= address && address <= end)?.name;
  }

  /** While running, the next refresh shows it. */
  #showChange(): void {
    if (this.running) this.happened();
    else this.lookNow();
  }

  // The same from the panels, which pause so that you can see what you did.

  setRegister(name: RegisterName, value: number): void {
    this.changeRegister(name, value);
    this.pause();
  }

  flipFlag(flag: keyof FlagsState): void {
    this.changeFlag(flag, !this.computer.cpu.flags[flag]);
    this.pause();
  }

  setByte(address: number, value: number): void {
    this.problem = this.changeByte(address, value);
    this.pause();
  }

  /**
   * Change one of the registers of the C64's video chip, even if the processor can't reach
   * it just now. Only the bits in `mask` change, as many registers have one for each sprite.
   */
  setVideoRegister(register: number, value: number, mask = 0xff): void {
    const { registers } = this.c64.vic;
    registers[register] = (registers[register] & ~mask) | (value & mask);
    this.c64.change({ vic: { registers } });
    this.#showChange();
    this.pause();
  }

  /** Pause if there was a reason to, and remember it. */
  protected checkStop({ stop, hit }: RunResult): void {
    const address = this.computer.currentInstruction();
    if (stop === "jammed") {
      this.lockedUp = true;
      this.stop = { reason: "jammed", address };
    } else if (hit) {
      this.stop = { reason: "breakpoint", address, when: this.computer.breakpoints[hit.breakpoint].when, hit };
    } else if (stop !== "arrived") {
      return;
    }
    this.running = false;
    this.goal = null;
  }

  protected get chunk(): number {
    return SAMPLE;
  }

  protected get pictureCycles(): number {
    return describe(this.computer).pictureCycles;
  }

  protected during<T extends { cycles: number } | undefined>(run: () => T): T {
    const doing = this.#routine();
    const result = run();
    if (result) this.#credit(doing, result.cycles);
    return result;
  }

  protected ranOn(cycles: number): void {
    this.#credit(this.#routine(), cycles);
    this.afterRunning();
  }

  protected afterRunning(): void {
    this.input.settle(this.computer.cpu.cycles);
  }

  protected wentBack(): void {
    this.input.goBack(this.computer.cpu.cycles);
    this.#hasOldKeys = true;
    this.afterRunning();
    this.#glowAgain();
  }

  /** Dim what came before, so that what this step touched stands out. */
  protected beforeShowingStep(): void {
    for (const glow of [this.glow, this.heat]) glow.fade(STEP_FADE_MS);
  }

  protected everyRefresh(now: number): void {
    if (now - this.#keptAt < KEEP_MS) return;
    this.#keptAt = now;
    this.keepMemory();
  }

  /** Finish the picture, looking now and then at which routine is running. */
  protected stepFrame(): void {
    let left = cyclesLeft(this.computer);
    while (left > SAMPLE) {
      const result = this.computer.run(SAMPLE);
      this.#credit(this.#routine(), result.cycles);
      this.checkStop(result);
      if (this.stop) return;
      left -= result.cycles;
    }
    const doing = this.#routine();
    const result = this.computer.runFrame();
    this.#credit(doing, result.cycles);
    this.checkStop(result);
  }

  /** The name of what is running now. */
  #routine(): string {
    this.names.update();
    return this.names.whereIs(this.computer.currentInstruction(), this.computer.regions());
  }

  #credit(routine: string, cycles: number): void {
    this.profile.add(routine, cycles);
    this.profile.pass(cycles);
  }

  // Showing

  protected takeLook(passed: number): void {
    const { computer } = this;
    const at = computer.currentInstruction();
    this.names.update();
    if (this.names.banks !== this.#markedFor) this.#markCode();
    const { cpu } = computer;
    if (!this.running) {
      // Changing something by hand takes no time, and shows as a change too.
      const [last, before] = this.#stops;
      this.#stops = [cpu, last && last.cycles !== cpu.cycles ? last : before];
    }
    this.look = {
      cpu,
      at,
      instruction: computer.disassemble(at, 1)[0].text,
      where: this.names.whereIs(at, computer.regions()),
      last: computer.recentCycles(1)[0],
      before: this.running ? null : this.#stops[1],
    };
    if (this.running) this.#fade(passed);
    const counts = { fetches: computer.fetches(), reads: computer.reads(), writes: computer.writes() };
    for (const glow of [this.glow, this.heat]) glow.light(counts);
    computer.clearCounts();
  }

  #fade(passed: number): void {
    for (const glow of [this.glow, this.heat]) {
      // With less motion asked for, show what was used since last time.
      if (this.calm) glow.clear();
      else glow.fade(passed * Math.min(1, this.pace / SLOW));
    }
  }
}

/** Whether two files have the same in them. */
function hasSameBytes(one: Uint8Array, other: Uint8Array): boolean {
  return one === other || (one.length === other.length && one.every((byte, index) => byte === other[index]));
}

/** How often some bus cycles used each address, as a machine counts them. */
function countsOf(cycles: BusCycle[]) {
  const none = () => new Uint32Array(0x10000);
  const counts = { fetches: none(), reads: none(), writes: none() };
  for (const { address, is_write, is_opcode_fetch, stalled } of cycles) {
    if (!stalled) counts[is_write ? "writes" : is_opcode_fetch ? "fetches" : "reads"][address]++;
  }
  return counts;
}
