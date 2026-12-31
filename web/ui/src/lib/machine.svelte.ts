import { untrack } from "svelte";
import type {
  BoardState, Breakpoint, BusCycle, CpuState, FlagsState, Goal, Hit, NewBreakpoint, Program, RomFiles, RunResult,
  SoundVoice,
} from "emu6502-wasm";
import { type Ahead, C64, Nes, programs } from "emu6502-wasm";
import { isSame, type Range, type When } from "./breakpoints";
import { Clock } from "./clock";
import { cyclesLeft, describe, nameOf, type Computer, type ComputerName } from "./computers";
import { Glow } from "./glow";
import { hex4 } from "./hex";
import { Input, type Mode } from "./input";
import { Names } from "./names";
import { Profile } from "./profile";
import { Saves, type Store } from "./saves";
import { Sound } from "./sound.svelte";

/** How much of each refresh the machine may use before the page would stall. */
const LONGEST_WORK_MS = 50;
/** Refreshes that take longer than this update the panels less often. */
const BUSY_MS = 12;
/**
 * How often to look at which routine is running. The odd number keeps it out
 * of step with the lines of the screen, or it would favor some routines.
 */
const SAMPLE = 487;
/** Panels with a lot to read change no more often than this. */
const STEADY_MS = 250;
/** Slower than this many cycles a second, single cycles can be read. */
const READABLE = 10;
/** Slower than this, the glow fades by what has run and not by the time. */
const SLOW = 1000;
/**
 * The bundled games prepare their graphics, then wait for you to get ready.
 * Skip that, so that the page opens on something moving.
 */
const HEAD_START_SECONDS = 1.9;
/** How much a step dims what earlier ones touched. */
const STEP_FADE_MS = 80;
/** With less motion asked for, how often the panels change. */
const CALM_UPDATE_MS = 500;
/**
 * How much of a step over or out to run at once, in pictures. That finishes most
 * routines. The rest runs at real speed.
 */
const STEP_AT_ONCE = 2;
/** Slower than this share of real speed there is no sound, as it would be too low to hear. */
const SLOWEST_HEARD = 0.1;
/** How often to look whether a cartridge has something new to keep. */
const KEEP_MS = 1000;

const NOT_PROGRAMS: Record<string, string> = {
  d64: "a disk image", g64: "a disk image", d71: "a disk image", d81: "a disk image",
  t64: "a tape image", tap: "a tape image", crt: "a C64 cartridge", zip: "a zip archive",
  fds: "a disk image", unf: "another kind of cartridge file", unif: "another kind of cartridge file",
};

export type RomName = keyof RomFiles;
export type Step = "cycle" | "instruction" | "frame";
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
}

/**
 * The C64 or NES on the page, and everything about how it is being run.
 * Components read this and never keep machine state of their own.
 */
export class Machine {
  computer: Computer = $state.raw(null!);
  program: Program | null = $state.raw(null);
  title = $state("");
  running = $state(true);
  /** Clock cycles a second. */
  speed = $state(0);
  mode: Mode = $state("joystick");
  look: Look = $state.raw(null!);
  /**
   * Goes up when panels with a lot to read should look again: a few times a
   * second, or at once when paused or slow enough to follow.
   */
  steady = $state(0);

  /** What went wrong with the last file, or nothing. */
  problem = $state("");
  /** The program ran an instruction that stops the processor for good. */
  lockedUp = $state(false);
  /** Why it paused by itself, until it moves on. */
  stop: Stop | null = $state.raw(null);
  /** Where a step that is taking a while will end. It runs until then. */
  goal: Goal | null = $state.raw(null);
  /** The share of the chosen speed this computer is managing. */
  actualSpeed = $state(1);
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
  /** Whether there is an earlier moment to step back to. */
  canGoBack = $state(true);
  /** Update panels gently, for people who ask for less motion. */
  calm = $state(false);

  /** What this computer plays with. None if its sound isn't emulated. */
  voices: SoundVoice[] = $state.raw([]);

  readonly input: Input;
  readonly sound: Sound;
  readonly glow = new Glow();
  /** The same for every single byte. */
  readonly heat = new Glow(0x10000);
  readonly profile = new Profile();
  /** What the current program calls its addresses. */
  names: Names = $state.raw(null!);

  #launch!: Launch;
  #roms: Partial<RomFiles> = {};
  #waiting: Partial<RomFiles> = {};
  #clock = new Clock();
  #time: () => number;
  #painters = new Set<(panels: boolean) => void>();
  #lookedAt = 0;
  #steadyAt = 0;
  #refreshes = 0;
  #busy = false;
  #ran = 0;
  #lost = 0;
  /** Cycles already run that aren't due yet. */
  #ahead = 0;
  #measuredAt = 0;
  /** It went back, so the keys that are down are the ones from then. */
  #hasOldKeys = false;
  /** How the program had set up its cartridge, while someone looks at another bank. */
  #boardBefore: BoardState | null = null;
  #saves: Saves;
  /** What the browser keeps of the cartridge's memory. */
  #saved: Uint8Array | null = null;
  #keptAt = 0;
  /** How many samples a second it is making for the page, or 0. */
  #soundRate = 0;
  /** The banks that showed when code was last marked by name. */
  #markedFor = "";
  /** The processor each of the last two times it stopped, latest first. */
  #stops: [CpuState | null, CpuState | null] = [null, null];
  /** Code that was known before any names. */
  #knownCode: Uint16Array | number[] = [];

  constructor(time: () => number = () => performance.now(), store: Store | null = null, sound = new Sound()) {
    this.sound = sound;
    this.#time = time;
    this.#saves = new Saves(store);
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

  get realTime(): number {
    return this.computer.cyclesPerSecond;
  }

  /** Clock cycles a second just now. A step doesn't dawdle, whatever is chosen. */
  get #pace(): number {
    return this.goal ? Math.max(this.speed, this.realTime) : this.speed;
  }

  /** Whether it is running as fast as a real one. */
  get atRealSpeed(): boolean {
    return this.running && this.#pace >= this.realTime;
  }

  /** Whether people can follow single clock cycles. */
  get readable(): boolean {
    return !this.running || this.#pace <= READABLE;
  }

  // What runs

  /** Run a bundled program. */
  start(program: Program): void {
    this.#begin({ title: program.name, mode: program.controls, computer: program.computer, program, file: program.file });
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
    this.keepsMemory = this.nes?.savedMemory() ? this.#saves.store !== null : null;
    this.#knownCode = computer.knownCode;
    this.names = this.#namesFor(launch, computer);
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
    this.#lookNow();
  }

  #switchOn({ file }: Launch, roms: Partial<RomFiles>) {
    const computer = new C64(roms);
    if (file) computer.loadProgram(file);
    else computer.waitForPrompt();
    return { computer, saved: null };
  }

  #insert({ file }: Launch) {
    const computer = new Nes(file!);
    // What was saved last can be newer than what the browser has. The same
    // cartridge may have been read from a disk again, so go by what is in it.
    const isRunning = this.nes && hasSameBytes(this.#launch.file!, file!);
    const latest = isRunning ? this.nes!.savedMemory() : undefined;
    const saved = latest ? null : this.#saves.load(file!);
    if (latest ?? saved) computer.restoreMemory((latest ?? saved)!);
    return { computer, saved };
  }

  #namesFor({ program, file }: Launch, computer: Computer): Names {
    const labels = program?.labels ?? [];
    if (!(computer instanceof Nes)) return new Names(labels, file ?? new Uint8Array(2));
    const { size } = computer.programWindows().at(-1)!;
    const count = computer.bankAt(0xffff) === undefined ? 0 : computer.chipSizes.ProgramRom / size;
    return new Names(labels, file!, { count, bankAt: (address) => computer.bankAt(address) });
  }

  /** Go by the names for what is showing now. */
  #markCode(): void {
    // Outside the program, code may be put where a variable was.
    const inProgram = this.names.labels().filter(({ address }) => this.names.inProgram(address));
    const marked = (as: boolean) => inProgram.filter(({ code }) => code === as).map(({ address }) => address);
    this.computer.knownCode = [...this.#knownCode, ...marked(true)];
    this.computer.knownData = marked(false);
    this.#markedFor = this.names.banks;
  }

  /**
   * Press the computer's own reset button. On a C64 that leads to its prompt, and
   * on an NES the game starts over.
   */
  pressReset(): void {
    this.input.releaseAll();
    this.#putBack();
    this.#hush();
    this.computer.reset();
    if (this.is("c64")) this.setMode("keyboard");
    this.lockedUp = false;
    this.stop = null;
    this.goal = null;
    this.#lookNow();
  }

  setMode(mode: Mode): void {
    this.input.setMode(mode);
    this.mode = mode;
  }

  // Running

  pause(): void {
    this.#halt();
    this.#lookNow();
  }

  /** Stop running, and give up on a step that isn't finished. */
  #halt(): void {
    this.running = false;
    this.goal = null;
    this.computer.forgetGoal();
    this.#hush();
  }

  // Sound

  /** Which voices nobody hears, in the order of `voices`. */
  get muted(): boolean[] {
    this.steady;
    return this.computer.muted;
  }

  /** Stop hearing a voice, or hear it again. The program can't tell. */
  mute(voice: number, muted: boolean): void {
    this.computer.mute(voice, muted);
    this.steady++;
  }

  /** Whether this voice is the only one that isn't muted. */
  hearsOnly(voice: number): boolean {
    return this.muted.every((muted, other) => muted === (other !== voice));
  }

  /** Mute every voice but one. If they are already, hear them all again. */
  hearOnly(voice: number): void {
    const isAlone = this.hearsOnly(voice);
    this.voices.forEach((_, other) => this.computer.mute(other, !isAlone && other !== voice));
    this.steady++;
  }

  /** Before it runs: have it make as many samples as the speakers will need, if anyone listens. */
  #listen(now: number): void {
    const share = this.#pace / this.realTime;
    const heard = this.running && !this.goal && this.voices.length > 0 && share >= SLOWEST_HEARD;
    const rate = heard ? this.sound.rate(share, now) : 0;
    if (rate === 0) this.#hush();
    else if (rate !== this.#soundRate) this.computer.soundRate = this.#soundRate = rate;
  }

  /** Fade out, and drop what isn't played yet. */
  #hush(): void {
    this.sound.hush();
    // Someone may be collecting samples from the browser's own console. Leave those.
    if (this.#soundRate === 0) return;
    this.computer.soundRate = this.#soundRate = 0;
    this.computer.takeSamples();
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
    this.#putBack();
    const shown = nes.programWindows().find((it) => it.chip === "ProgramRom" && it.bank === bank);
    if (shown) return shown.start;
    this.#halt();
    const before = nes.board;
    const at = nes.showBank(bank) ?? null;
    if (at !== null) {
      this.#boardBefore = before;
      this.lookingAt = bank;
    }
    this.#lookNow();
    return at;
  }

  /** Give the program back the bank it chose, before it goes on or anyone looks away. */
  #putBack(): void {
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
    nes.change({ cartridge: { board: this.#boardBefore } });
    this.names.update();
    try {
      return look();
    } finally {
      nes.change({ cartridge: { board: shown } });
      this.names.update();
    }
  }

  /** What the next instruction will do when it runs. */
  lookAhead(): Ahead {
    return this.asItRuns(() => this.computer.lookAhead());
  }

  /** Stop looking at another bank. */
  lookAway(): void {
    this.#putBack();
    this.#lookNow();
  }

  /** Have the browser keep what the cartridge's battery would, if that is new. */
  keepMemory(): void {
    const memory = this.nes?.savedMemory();
    if (!memory || this.#saved?.every((byte, index) => byte === memory[index])) return;
    this.keepsMemory = this.#saves.keep(this.#launch.file!, memory);
    if (this.keepsMemory) this.#saved = memory;
  }

  resume(): void {
    this.#halt();
    this.#clock.restart();
    this.#ahead = 0;
    this.running = !this.lockedUp;
    if (!this.running) return;
    this.#putBack();
    this.stop = null;
    this.#dropOldKeys();
  }

  /** Before running on for long, swap keys from the past for those held now. */
  #dropOldKeys(): void {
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

  /**
   * Pause, then run some cycles, instructions or frames. A breakpoint on the
   * way ends it early.
   */
  step(step: Step, count = 1): void {
    this.#halt();
    this.#putBack();
    this.stop = null;
    for (let done = 0; done < count && !this.lockedUp && !this.stop; done++) {
      if (step === "frame") {
        this.#stepFrame();
        continue;
      }
      const doing = this.#routine();
      const result = step === "cycle" ? this.computer.run(1) : this.computer.stepInstruction();
      this.#credit(doing, result.cycles);
      this.#checkStop(result);
    }
    this.#showStep();
  }

  /**
   * Pause, then go back an instruction or several, to exactly how things were.
   * Returns how many, which is 0 if there is nothing further back.
   */
  back(count = 1): number {
    this.#halt();
    this.#putBack();
    const went = this.computer.back(count);
    if (went > 0) {
      this.stop = null;
      this.lockedUp = false;
      this.input.goBack(this.computer.cpu.cycles);
      this.#hasOldKeys = true;
      this.#afterRunning();
      this.#glowAgain();
    }
    this.#lookNow();
    return went;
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

  /** Pause, then run one instruction, or a whole routine if it calls one. */
  stepOver(): void {
    this.#travel((cycles) => this.computer.stepOver(cycles));
  }

  /**
   * Pause, then run until the current routine returns. If nothing called it,
   * returns false and only pauses.
   */
  stepOut(): boolean {
    return this.#travel((cycles) => this.computer.stepOut(cycles));
  }

  /** Pause, then run until the instruction at an address is next. */
  runTo(address: number): void {
    this.#travel((cycles) => this.computer.runTo(address, cycles));
  }

  /** Set off, and if it takes long, leave the rest to `refresh`. */
  #travel(start: (cycles: number) => RunResult | undefined): boolean {
    this.#halt();
    if (this.lockedUp) return true;
    this.#putBack();
    let doing = this.#routine();
    let result = start(SAMPLE);
    if (result) this.stop = null;
    for (let left = STEP_AT_ONCE * describe(this.computer).pictureCycles; result; result = this.computer.run(SAMPLE)) {
      this.#credit(doing, result.cycles);
      doing = this.#routine();
      left -= result.cycles;
      if (result.stop !== "cycles") {
        this.#checkStop(result);
        break;
      }
      if (left <= 0) {
        this.goal = this.computer.goal;
        this.#clock.restart();
        this.#ahead = 0;
        this.running = true;
        this.#dropOldKeys();
        break;
      }
    }
    this.#showStep();
    return result !== undefined;
  }

  #showStep(): void {
    this.#afterRunning();
    // Dim what came before, so that what this step touched stands out.
    for (const glow of [this.glow, this.heat]) glow.fade(STEP_FADE_MS);
    this.#lookNow();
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
    if (!this.running) this.#lookNow();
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

  /** Run for the time since the last call, then update what is shown. */
  refresh(now: number): void {
    const started = this.#time();
    const wasRunning = this.running;
    this.#listen(now);
    if (wasRunning) {
      let owed = this.#clock.advance(now, this.#pace) - this.#ahead;
      while (owed > 0) {
        const most = Math.min(owed, SAMPLE);
        const result = this.computer.run(most);
        const { cycles } = result;
        owed -= cycles;
        this.#ran += cycles;
        this.#credit(this.#routine(), cycles);
        this.input.settle(this.computer.cpu.cycles);
        this.#checkStop(result);
        if (!this.running) break;
        if (owed > 0 && this.#time() - started > LONGEST_WORK_MS) {
          this.#lost += owed;
          owed = 0;
        }
      }
      this.#ahead = Math.max(0, -owed);
      if (!this.running) this.#hush();
      else if (this.#soundRate > 0) this.sound.play(this.computer.takeSamples());
      this.#afterRunning();
    }
    this.#measure(now);
    if (now - this.#keptAt >= KEEP_MS) {
      this.#keptAt = now;
      this.keepMemory();
    }
    this.#refreshes++;
    const wait = this.calm ? CALM_UPDATE_MS : 0;
    const due = now - this.#lookedAt >= wait && (!this.#busy || this.#refreshes % 4 === 0);
    const stopped = wasRunning && !this.running;
    // Someone may change the paused machine from the browser's own console.
    const idle = !this.running && now - this.#lookedAt >= STEADY_MS;
    if (stopped || idle || (due && this.running)) this.#lookNow(now);
    else this.#paint(false);
    this.#busy = this.#time() - started > BUSY_MS;
  }

  /** Pause if there was a reason to, and remember it. */
  #checkStop({ stop, hit }: RunResult): void {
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

  #afterRunning(): void {
    this.input.settle(this.computer.cpu.cycles);
  }

  /** Finish the picture, looking now and then at which routine is running. */
  #stepFrame(): void {
    let left = cyclesLeft(this.computer);
    while (left > SAMPLE) {
      const result = this.computer.run(SAMPLE);
      this.#credit(this.#routine(), result.cycles);
      this.#checkStop(result);
      if (this.stop) return;
      left -= result.cycles;
    }
    const doing = this.#routine();
    const result = this.computer.runFrame();
    this.#credit(doing, result.cycles);
    this.#checkStop(result);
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

  /** Once a second, work out how much of the wanted speed we managed. */
  #measure(now: number): void {
    if (now - this.#measuredAt < 1000) return;
    this.#measuredAt = now;
    const wanted = this.#ran + this.#lost;
    this.actualSpeed = wanted > 0 ? this.#ran / wanted : 1;
    this.#ran = this.#lost = 0;
  }

  // Showing

  /** Call something on every refresh, and say if the panels are due too. */
  onPaint(painter: (panels: boolean) => void): () => void {
    this.#painters.add(painter);
    // Untracked, so that painting doesn't tie the caller to what it reads.
    untrack(() => painter(true));
    return () => this.#painters.delete(painter);
  }

  #lookNow(now = this.#lookedAt): void {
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
    this.canGoBack = this.running || computer.canGoBack;
    if (this.running) this.#fade(now - this.#lookedAt);
    const counts = { fetches: computer.fetches(), reads: computer.reads(), writes: computer.writes() };
    for (const glow of [this.glow, this.heat]) glow.light(counts);
    computer.clearCounts();
    if (this.readable || now - this.#steadyAt >= STEADY_MS) {
      this.steady++;
      this.#steadyAt = now;
    }
    this.#lookedAt = now;
    this.#paint(true);
  }

  #fade(passed: number): void {
    for (const glow of [this.glow, this.heat]) {
      // With less motion asked for, show what was used since last time.
      if (this.calm) glow.clear();
      else glow.fade(passed * Math.min(1, this.#pace / SLOW));
    }
  }

  #paint(panels: boolean): void {
    for (const painter of this.#painters) painter(panels);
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
