import { untrack } from "svelte";
import type {
  Breakpoint, BusCycle, CpuState, FlagsState, Goal, Hit, NewBreakpoint, Program, RomFiles, RunResult,
} from "emu6502-wasm";
import { C64, programs } from "emu6502-wasm";
import { isSame, type Range, type When } from "./breakpoints";
import { Clock } from "./clock";
import { Glow } from "./glow";
import { hex4 } from "./hex";
import { Input, type Mode } from "./input";
import { Names } from "./names";
import { Profile } from "./profile";

/** How much of each refresh the C64 may use before the page would stall. */
const LONGEST_WORK_MS = 50;
/** Refreshes that take longer than this update the panels less often. */
const BUSY_MS = 12;
/**
 * How often to look at which routine is running. The odd number keeps it out
 * of step with the screen's 63-cycle lines, or it would favor some routines.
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
/** How many lines the video chip draws for a picture, borders included. */
const LINES = 312;
const LINE_CYCLES = 63;
/** How much a step dims what earlier ones touched. */
const STEP_FADE_MS = 80;
/** With less motion asked for, how often the panels change. */
const CALM_UPDATE_MS = 500;
/**
 * How much of a step over or out to run at once, in cycles. That is two
 * pictures, which finishes most routines. The rest runs at real speed.
 */
const STEP_AT_ONCE = 2 * LINES * LINE_CYCLES;

const NOT_PROGRAMS: Record<string, string> = {
  d64: "a disk image", g64: "a disk image", d71: "a disk image", d81: "a disk image",
  t64: "a tape image", tap: "a tape image", crt: "a cartridge", zip: "a zip archive",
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
}

/** Why the C64 paused by itself. */
export type Stop =
  | { reason: "jammed"; /** The instruction it is at. */ address: number }
  | { reason: "breakpoint"; address: number; /** What that waited for. */ when: When; hit: Hit };

/** What to run, so that it can be started again with other ROMs. */
interface Launch {
  title: string;
  mode: Mode;
  program: Program | null;
  prg: Uint8Array | null;
}

/**
 * The C64 on the page, and everything about how it is being run. Components
 * read this and never keep machine state of their own.
 */
export class Machine {
  c64: C64 = $state.raw(null!);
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
  /** Hardware the program has used that isn't emulated. */
  missing: string[] = $state.raw([]);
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
  /** Whether there is an earlier moment to step back to. */
  canGoBack = $state(true);
  /** Update panels gently, for people who ask for less motion. */
  calm = $state(false);

  readonly input: Input;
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

  constructor(time: () => number = () => performance.now()) {
    this.#time = time;
    this.input = new Input({
      joystick: (joystick2) => this.c64.change({ joystick2 }),
      press: (key) => this.c64.press(key),
      release: (key) => this.c64.release(key),
    });
    this.start(programs()[0]);
    this.speed = this.realTime;
  }

  get realTime(): number {
    return this.c64.cyclesPerSecond;
  }

  /** Clock cycles a second just now. A step doesn't dawdle, whatever is chosen. */
  get #pace(): number {
    return this.goal ? Math.max(this.speed, this.realTime) : this.speed;
  }

  /** Whether the C64 is running as fast as a real one. */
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
    this.#begin({ title: program.name, mode: program.controls, program, prg: program.prg });
  }

  /** Start the C64 as if it had just been switched on. */
  startAtPrompt(): void {
    this.#begin({ title: "C64 prompt", mode: "keyboard", program: null, prg: null });
  }

  /** Start the current program from the beginning. */
  restart(): void {
    this.#begin(this.#launch);
  }

  /** Run someone's own `.prg` file. If it can't be, the current one goes on. */
  async openFile(file: File): Promise<boolean> {
    const extension = file.name.split(".").pop()?.toLowerCase() ?? "";
    const kind = NOT_PROGRAMS[extension];
    if (kind) {
      this.problem = `${file.name} is ${kind}, which can't be loaded yet. Choose a .prg file.`;
      return false;
    }
    // Any bytes look like a program, so go by the name.
    if (extension !== "prg") {
      this.problem = `${file.name} isn't a C64 program. Choose a .prg file.`;
      return false;
    }
    return this.#attempt(file, (prg) =>
      this.#begin({ title: file.name, mode: "joystick", program: null, prg }),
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
    const c64 = new C64(roms);
    if (launch.prg) c64.loadProgram(launch.prg);
    else c64.waitForPrompt();
    // Outside the program, code may be put where a variable was.
    const names = new Names(launch.program?.labels ?? [], launch.prg ?? new Uint8Array(2));
    const inProgram = names.labels().filter(({ address }) => names.inProgram(address));
    const marked = (as: boolean) => inProgram.filter(({ code }) => code === as).map(({ address }) => address);
    c64.knownCode = [...c64.knownCode, ...marked(true)];
    c64.knownData = marked(false);
    if (launch.program) c64.run(HEAD_START_SECONDS * c64.cyclesPerSecond);

    if (this.c64) this.input.releaseAll();
    if (launch === this.#launch) c64.breakpoints = this.c64.breakpoints;
    // The browser may keep the old one for a while, and these are large.
    if (this.c64) this.c64.mostCopies = 0;
    this.#hasOldKeys = false;
    this.c64 = c64;
    this.#launch = launch;
    this.#roms = roms;
    this.names = names;
    this.program = launch.program;
    this.title = launch.title;
    this.setMode(launch.mode);
    this.problem = "";
    this.missing = [];
    this.lockedUp = false;
    this.stop = null;
    this.goal = null;
    this.glow.clear();
    this.heat.clear();
    this.profile.clear();
    c64.clearCounts();
    this.resume();
    this.#lookNow();
  }

  /** Press the C64's own reset button. That leads to its prompt. */
  pressReset(): void {
    this.input.releaseAll();
    this.c64.reset();
    this.setMode("keyboard");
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
    this.c64.forgetGoal();
  }

  resume(): void {
    this.#halt();
    this.#clock.restart();
    this.#ahead = 0;
    this.running = !this.lockedUp;
    if (!this.running) return;
    this.stop = null;
    this.#dropOldKeys();
  }

  /** Before running on for long, swap keys from the past for those held now. */
  #dropOldKeys(): void {
    if (!this.#hasOldKeys) return;
    this.c64.releaseAllKeys();
    this.c64.change({ joystick2: { up: false, down: false, left: false, right: false, fire: false } });
    this.input.pressAgain();
    this.#hasOldKeys = false;
  }

  /**
   * Pause, then run some cycles, instructions or frames. A breakpoint on the
   * way ends it early.
   */
  step(step: Step, count = 1): void {
    this.#halt();
    this.stop = null;
    for (let done = 0; done < count && !this.lockedUp && !this.stop; done++) {
      if (step === "frame") {
        this.#stepFrame();
        continue;
      }
      const doing = this.#routine();
      const result = step === "cycle" ? this.c64.run(1) : this.c64.stepInstruction();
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
    const went = this.c64.back(count);
    if (went > 0) {
      this.stop = null;
      this.lockedUp = false;
      this.input.goBack(this.c64.cpu.cycles);
      this.#hasOldKeys = true;
      this.#afterRunning();
      this.#glowAgain();
    }
    this.#lookNow();
    return went;
  }

  /** Light what ran just before now, the last instruction brightest. */
  #glowAgain(): void {
    const recent = this.c64.recentCycles(256);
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
    this.#travel((cycles) => this.c64.stepOver(cycles));
  }

  /**
   * Pause, then run until the current routine returns. If nothing called it,
   * returns false and only pauses.
   */
  stepOut(): boolean {
    return this.#travel((cycles) => this.c64.stepOut(cycles));
  }

  /** Pause, then run until the instruction at an address is next. */
  runTo(address: number): void {
    this.#travel((cycles) => this.c64.runTo(address, cycles));
  }

  /** Set off, and if it takes long, leave the rest to `refresh`. */
  #travel(start: (cycles: number) => RunResult | undefined): boolean {
    this.#halt();
    if (this.lockedUp) return true;
    let doing = this.#routine();
    let result = start(SAMPLE);
    if (result) this.stop = null;
    for (let left = STEP_AT_ONCE; result; result = this.c64.run(SAMPLE)) {
      this.#credit(doing, result.cycles);
      doing = this.#routine();
      left -= result.cycles;
      if (result.stop !== "cycles") {
        this.#checkStop(result);
        break;
      }
      if (left <= 0) {
        this.goal = this.c64.goal;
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
    return this.c64.breakpoints;
  }

  set breakpoints(list: Iterable<NewBreakpoint | number>) {
    this.c64.breakpoints = list;
    this.steady++;
  }

  /** Add one. It replaces any for the same thing at the same place. */
  addBreakpoint({ address, ...added }: NewBreakpoint): void {
    const first = added.first ?? address!;
    const it = { last: first, when: "run" as When, ...added, first };
    const all = this.c64.breakpoints;
    const at = all.findIndex((other) => isSame(other, it));
    this.breakpoints = at < 0 ? [...all, it] : all.with(at, it as Breakpoint);
  }

  /**
   * Add or remove a breakpoint: the one at a line of code, if all it gets is an
   * address. Returns whether it is there now.
   */
  toggleBreakpoint(place: number | (Range & { when: When })): boolean {
    const it = typeof place === "number" ? { first: place, last: place, when: "run" as When } : place;
    const all = this.c64.breakpoints;
    const others = all.filter((other) => !isSame(other, it));
    const adding = others.length === all.length;
    this.breakpoints = adding ? [...all, it] : others;
    return adding;
  }

  // Changing things

  /** Change a register. Changing PC starts a new instruction there. */
  changeRegister(name: RegisterName, value: number): void {
    if (name === "pc") {
      this.c64.jumpTo(value);
      this.lockedUp = false;
      this.stop = null;
    } else {
      this.c64.change({ cpu: { [name]: value } });
    }
    this.#showChange();
  }

  changeFlag(flag: keyof FlagsState, value: boolean): void {
    this.c64.change({ cpu: { flags: { [flag]: value } } });
    this.#showChange();
  }

  /** Change a byte of memory. If the change can't be seen, returns why. */
  changeByte(address: number, value: number): string {
    this.c64.poke(address, value);
    this.#showChange();
    if (this.c64.peek(address) === value) return "";
    const area = this.#areaOf(address);
    return area?.endsWith("ROM")
      ? `${hex4(address)} shows the ${area}, which can't change. The RAM underneath now has your value.`
      : `${hex4(address)} belongs to the ${area?.toLowerCase()}, which doesn't read back what is put there.`;
  }

  #areaOf(address: number): string | undefined {
    return this.c64.regions().find(({ start, end }) => start <= address && address <= end)?.name;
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
    this.changeFlag(flag, !this.c64.cpu.flags[flag]);
    this.pause();
  }

  setByte(address: number, value: number): void {
    this.problem = this.changeByte(address, value);
    this.pause();
  }

  /** Run for the time since the last call, then update what is shown. */
  refresh(now: number): void {
    const started = this.#time();
    const wasRunning = this.running;
    if (wasRunning) {
      let owed = this.#clock.advance(now, this.#pace) - this.#ahead;
      while (owed > 0) {
        const most = Math.min(owed, SAMPLE);
        const result = this.c64.run(most);
        const { cycles } = result;
        owed -= cycles;
        this.#ran += cycles;
        this.#credit(this.#routine(), cycles);
        this.input.settle(this.c64.cpu.cycles);
        this.#checkStop(result);
        if (!this.running) break;
        if (owed > 0 && this.#time() - started > LONGEST_WORK_MS) {
          this.#lost += owed;
          owed = 0;
        }
      }
      this.#ahead = Math.max(0, -owed);
      this.#afterRunning();
    }
    this.#measure(now);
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
    const address = this.c64.currentInstruction();
    if (stop === "jammed") {
      this.lockedUp = true;
      this.stop = { reason: "jammed", address };
    } else if (hit) {
      this.stop = { reason: "breakpoint", address, when: this.c64.breakpoints[hit.breakpoint].when, hit };
    } else if (stop !== "arrived") {
      return;
    }
    this.running = false;
    this.goal = null;
  }

  #afterRunning(): void {
    this.input.settle(this.c64.cpu.cycles);
    const missing = this.c64.missingHardware();
    if (missing.length !== this.missing.length) this.missing = missing;
  }

  /** Finish the picture, looking now and then at which routine is running. */
  #stepFrame(): void {
    const { line, cycle } = this.c64.vic;
    let left = (LINES - line) * LINE_CYCLES - cycle;
    while (left > SAMPLE) {
      const result = this.c64.run(SAMPLE);
      this.#credit(this.#routine(), result.cycles);
      this.#checkStop(result);
      if (this.stop) return;
      left -= result.cycles;
    }
    const doing = this.#routine();
    const result = this.c64.runFrame();
    this.#credit(doing, result.cycles);
    this.#checkStop(result);
  }

  /** The name of what is running now. */
  #routine(): string {
    return this.names.whereIs(this.c64.currentInstruction(), this.c64.regions());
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
    const { c64 } = this;
    const at = c64.currentInstruction();
    this.look = {
      cpu: c64.cpu,
      at,
      instruction: c64.disassemble(at, 1)[0].text,
      where: this.names.whereIs(at, c64.regions()),
      last: c64.recentCycles(1)[0],
    };
    this.canGoBack = this.running || c64.canGoBack;
    if (this.running) this.#fade(now - this.#lookedAt);
    const counts = { fetches: c64.fetches(), reads: c64.reads(), writes: c64.writes() };
    for (const glow of [this.glow, this.heat]) glow.light(counts);
    c64.clearCounts();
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

/** How often some bus cycles used each address, as the C64 counts them. */
function countsOf(cycles: BusCycle[]) {
  const none = () => new Uint32Array(0x10000);
  const counts = { fetches: none(), reads: none(), writes: none() };
  for (const { address, is_write, is_opcode_fetch, stalled } of cycles) {
    if (!stalled) counts[is_write ? "writes" : is_opcode_fetch ? "fetches" : "reads"][address]++;
  }
  return counts;
}
