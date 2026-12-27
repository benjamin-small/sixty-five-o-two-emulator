import type { BusCycle, CpuState, Program, RomFiles } from "emu6502-wasm";
import { C64, programs } from "emu6502-wasm";
import { Clock } from "./clock";
import { Glow } from "./glow";
import { Input, type Mode } from "./input";
import { Names } from "./names";

/** How much of each refresh the C64 may use before the page would stall. */
const LONGEST_WORK_MS = 50;
/** Refreshes that take longer than this update the panels less often. */
const BUSY_MS = 12;
const SLICE = 5_000;
/**
 * The bundled games prepare their graphics, then wait for you to get ready.
 * Skip that, so that the page opens on something moving.
 */
const HEAD_START_SECONDS = 1.9;
/** With less motion asked for, how often the panels change. */
const CALM_UPDATE_MS = 500;

const NOT_PROGRAMS: Record<string, string> = {
  d64: "a disk image", g64: "a disk image", d71: "a disk image", d81: "a disk image",
  t64: "a tape image", tap: "a tape image", crt: "a cartridge", zip: "a zip archive",
};

export type RomName = keyof RomFiles;
export type Step = "cycle" | "instruction" | "frame";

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

  /** What went wrong with the last file, or nothing. */
  problem = $state("");
  /** Hardware the program has used that isn't emulated. */
  missing: string[] = $state.raw([]);
  /** The program ran an instruction that stops the processor for good. */
  lockedUp = $state(false);
  /** The share of the chosen speed this computer is managing. */
  actualSpeed = $state(1);
  /** The names of the ROM files people have supplied. */
  romNames: Partial<Record<RomName, string>> = $state.raw({});
  /** The C64 can't start with some of those yet, so it isn't using them. */
  romsWaiting = $state(false);
  /** Update panels gently, for people who ask for less motion. */
  calm = $state(false);

  readonly input: Input;
  readonly glow = new Glow();

  #launch!: Launch;
  #roms: Partial<RomFiles> = {};
  #waiting: Partial<RomFiles> = {};
  #names!: Names;
  #clock = new Clock();
  #time: () => number;
  #painters = new Set<(panels: boolean) => void>();
  #lookedAt = 0;
  #refreshes = 0;
  #busy = false;
  #ran = 0;
  #lost = 0;
  #measuredAt = 0;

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

  /** Whether the C64 is running as fast as a real one. */
  get atRealSpeed(): boolean {
    return this.running && this.speed >= this.realTime;
  }

  // What runs

  /** Run a bundled program. */
  start(program: Program): void {
    this.#begin({ title: program.name, mode: "joystick", program, prg: program.prg });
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
    if (launch.program) c64.run(HEAD_START_SECONDS * c64.cyclesPerSecond);

    if (this.c64) this.input.releaseAll();
    this.c64 = c64;
    this.#launch = launch;
    this.#roms = roms;
    this.#names = new Names(launch.program?.labels ?? [], launch.prg ?? new Uint8Array(2));
    this.program = launch.program;
    this.title = launch.title;
    this.setMode(launch.mode);
    this.problem = "";
    this.missing = [];
    this.lockedUp = false;
    this.glow.clear();
    c64.clearCounts();
    this.resume();
    this.#lookNow();
  }

  setMode(mode: Mode): void {
    this.input.setMode(mode);
    this.mode = mode;
  }

  // Running

  pause(): void {
    this.running = false;
    this.#lookNow();
  }

  resume(): void {
    this.#clock.restart();
    this.running = !this.lockedUp;
  }

  /** Pause, then run one cycle, instruction or frame. */
  step(step: Step): void {
    this.running = false;
    if (step === "cycle") this.c64.tick();
    else if (step === "instruction") this.c64.stepInstruction();
    else this.c64.runFrame();
    this.#afterRunning();
    this.#lookNow();
  }

  /** Run for the time since the last call, then update what is shown. */
  refresh(now: number): void {
    const started = this.#time();
    const wasRunning = this.running;
    if (wasRunning) {
      let owed = this.#clock.advance(now, this.speed);
      while (owed > 0) {
        const { cycles, stop } = this.c64.run(Math.min(owed, SLICE));
        owed -= cycles;
        this.#ran += cycles;
        if (stop === "jammed") {
          this.running = false;
          this.lockedUp = true;
          break;
        }
        if (stop === "breakpoint") {
          this.running = false;
          break;
        }
        if (this.#time() - started > LONGEST_WORK_MS) {
          this.#lost += owed;
          break;
        }
      }
      this.#afterRunning();
    }
    this.#measure(now);
    this.#refreshes++;
    const wait = this.calm ? CALM_UPDATE_MS : 0;
    const due = now - this.#lookedAt >= wait && (!this.#busy || this.#refreshes % 4 === 0);
    const stopped = wasRunning && !this.running;
    if (stopped || (due && this.running)) this.#lookNow(now);
    else if (due) this.#paint(true, now);
    else this.#paint(false, now);
    this.#busy = this.#time() - started > BUSY_MS;
  }

  #afterRunning(): void {
    this.input.settle(this.c64.cpu.cycles);
    const missing = this.c64.missingHardware();
    if (missing.length !== this.missing.length) this.missing = missing;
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
    return () => this.#painters.delete(painter);
  }

  #lookNow(now = this.#lookedAt): void {
    const { c64 } = this;
    const at = c64.currentInstruction();
    this.look = {
      cpu: c64.cpu,
      at,
      instruction: c64.disassemble(at, 1)[0].text,
      where: this.#names.whereIs(at, c64.regions()),
      last: c64.recentCycles(1)[0],
    };
    this.#paint(true, now, true);
  }

  #paint(panels: boolean, now: number, looked = false): void {
    if (panels) {
      if (this.calm) {
        // Show what was used since last time, with no fading.
        if (looked) this.glow.clear();
      } else {
        this.glow.fade(now - this.#lookedAt);
      }
      if (looked) {
        const { c64 } = this;
        this.glow.light({ fetches: c64.fetches(), reads: c64.reads(), writes: c64.writes() });
        c64.clearCounts();
      }
      this.#lookedAt = now;
    }
    for (const painter of this.#painters) painter(panels);
  }
}
