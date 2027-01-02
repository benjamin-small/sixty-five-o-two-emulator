import { untrack } from "svelte";
import type { RunResult, SoundVoice } from "emu6502-wasm";
import { Clock } from "./clock";
import { Sound } from "./sound.svelte";

/** How much of each refresh the machine may use before the page would stall. */
const LONGEST_WORK_MS = 50;
/** Refreshes that take longer than this update the panels less often. */
const BUSY_MS = 12;
/** Panels with a lot to read change no more often than this. */
const STEADY_MS = 250;
/** Slower than this many cycles a second, single cycles can be read. */
const READABLE = 10;
/** With less motion asked for, how often the panels change. */
const CALM_UPDATE_MS = 500;
/**
 * How much of a step over or out to run at once, in pictures. That finishes most
 * routines. The rest runs at real speed.
 */
const STEP_AT_ONCE = 2;
/** Slower than this share of real speed there is no sound, as it would be too low to hear. */
const SLOWEST_HEARD = 0.1;

export type Step = "cycle" | "instruction" | "frame";

/** What every computer from the library can do, and what running one takes. */
export interface Runnable {
  readonly cyclesPerSecond: number;
  readonly canGoBack: boolean;
  /** Each computer has kinds of its own. */
  readonly goal: { kind: string; address: number | null } | null;
  readonly muted: boolean[];
  soundRate: number;
  run(cycles: number): Ran;
  stepInstruction(): Ran;
  stepOver(cycles: number): Ran;
  stepOut(cycles: number): Ran | undefined;
  runTo(address: number, cycles: number): Ran;
  back(count: number): number;
  forgetGoal(): void;
  mute(voice: number, muted: boolean): void;
  takeSamples(): Float32Array;
}

/** What running gives back. Each computer has reasons of its own to stop. */
type Ran = Pick<RunResult, "cycles"> & { stop: string };

/**
 * A computer on the page, and how it is being run: whether, how fast, in steps,
 * backwards, and heard. What only one kind of computer has is in the classes made
 * from this. Components read those and never keep machine state of their own.
 */
export abstract class Runner<C extends Runnable, Stop> {
  computer: C = $state.raw(null!);
  title = $state("");
  running = $state(true);
  /** Clock cycles a second. */
  speed = $state(0);
  /**
   * Goes up when panels with a lot to read should look again: a few times a
   * second, or at once when paused or slow enough to follow.
   */
  steady = $state(0);

  /** What went wrong with the last file, or nothing. */
  problem = $state("");
  /** It can't go on from here. */
  lockedUp = $state(false);
  /** Why it paused by itself, until it moves on. */
  stop: Stop | null = $state.raw(null);
  /** Where a step that is taking a while will end. It runs until then. */
  goal: C["goal"] = $state.raw(null);
  /** The share of the chosen speed this computer is managing. */
  actualSpeed = $state(1);
  /** Whether there is an earlier moment to step back to. */
  canGoBack = $state(true);
  /** Update panels gently, for people who ask for less motion. */
  calm = $state(false);

  /** What a step can be. */
  readonly steps: Step[] = ["cycle", "instruction", "frame"];

  /** What this computer plays with. None if its sound isn't emulated. */
  voices: SoundVoice[] = $state.raw([]);
  readonly sound: Sound;

  #clock = new Clock();
  #time: () => number;
  #painters = new Set<(panels: boolean) => void>();
  #watchers = new Set<() => void>();
  #lookedAt = 0;
  #steadyAt = 0;
  #refreshes = 0;
  #busy = false;
  #ran = 0;
  #lost = 0;
  /** Cycles already run that aren't due yet. */
  #ahead = 0;
  #measuredAt = 0;
  /** How many samples a second it is making for the page, or 0. */
  #soundRate = 0;

  constructor(time: () => number, sound: Sound) {
    this.#time = time;
    this.sound = sound;
  }

  // What each kind of computer does in its own way

  /** How many cycles to run at once, before looking at what is going on. */
  protected abstract get chunk(): number;
  /** About how many clock cycles it takes to draw a picture. */
  protected abstract get pictureCycles(): number;
  /** Finish the picture, or stop on the way there. */
  protected abstract stepFrame(): void;
  /** Pause if there was a reason to, and remember it. */
  protected abstract checkStop(result: ReturnType<C["run"]>): void;
  /** Look at the machine for the panels, this many milliseconds after the last time. */
  protected abstract takeLook(passed: number): void;
  /** Undo what was only for looking at, as it is about to run. */
  protected beforeRunning(): void {}
  /** The same, when it will run on for long. */
  protected beforeRunningOn(): void {}
  /** Run part of a step, and keep track of what that was. */
  protected during<T extends Ran | undefined>(run: () => T): T {
    return run();
  }
  /** It has just run this many cycles, with more to come. */
  protected ranOn(_cycles: number): void {}
  /** A step has ended, or set off. */
  protected afterRunning(): void {}
  /** It is at an earlier moment now. */
  protected wentBack(): void {}
  /** What the last step did should stand out. */
  protected beforeShowingStep(): void {}
  /** Something to do now and then, whether it runs or not. */
  protected everyRefresh(_now: number): void {}

  get realTime(): number {
    return this.computer.cyclesPerSecond;
  }

  /** Clock cycles a second just now. A step doesn't dawdle, whatever is chosen. */
  protected get pace(): number {
    return this.goal ? Math.max(this.speed, this.realTime) : this.speed;
  }

  /** Whether it is running as fast as a real one. */
  get atRealSpeed(): boolean {
    return this.running && this.pace >= this.realTime;
  }

  /** Whether people can follow single clock cycles. */
  get readable(): boolean {
    return !this.running || this.pace <= READABLE;
  }

  // Running

  pause(): void {
    this.halt();
    this.lookNow();
  }

  /** Stop running, and give up on a step that isn't finished. */
  protected halt(): void {
    this.#halt();
    this.happened();
  }

  #halt(): void {
    this.running = false;
    this.goal = null;
    this.computer.forgetGoal();
    this.hush();
  }

  resume(): void {
    // Nobody paused it, if it was running.
    this.#halt();
    this.#clock.restart();
    this.#ahead = 0;
    this.running = !this.lockedUp;
    if (!this.running) return;
    this.beforeRunning();
    this.stop = null;
    this.beforeRunningOn();
    this.happened();
  }

  /**
   * Run on as fast as this computer can, until something pauses it or there is no need to go
   * on, but for no more than this many cycles. Nobody sees what happens on the way.
   */
  hurry(isEnough: () => boolean, most: number): void {
    for (let left = most; this.running && left > 0 && !isEnough(); ) left -= this.#runSome(this.chunk);
    if (!this.running) this.hush();
    this.#clock.restart();
    this.#ahead = 0;
    this.lookNow();
  }

  /**
   * Pause, then run some cycles, instructions or frames. A breakpoint on the
   * way ends it early.
   */
  step(step: Step, count = 1): void {
    this.halt();
    this.beforeRunning();
    this.stop = null;
    for (let done = 0; done < count && !this.lockedUp && !this.stop; done++) {
      if (step === "frame") {
        this.stepFrame();
        this.happened();
        continue;
      }
      const result = this.during(() => (step === "cycle" ? this.computer.run(1) : this.computer.stepInstruction()));
      this.checkStop(result as ReturnType<C["run"]>);
      this.happened();
    }
    this.#showStep();
  }

  /**
   * Pause, then go back an instruction or several, to exactly how things were.
   * Returns how many, which is 0 if there is nothing further back.
   */
  back(count = 1): number {
    this.halt();
    this.beforeRunning();
    const went = this.computer.back(count);
    if (went > 0) {
      this.stop = null;
      this.lockedUp = false;
      this.wentBack();
    }
    this.lookNow();
    return went;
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
  #travel(start: (cycles: number) => Ran | undefined): boolean {
    this.halt();
    if (this.lockedUp) return true;
    this.beforeRunning();
    let result = this.during(() => start(this.chunk));
    if (result) this.stop = null;
    for (let left = STEP_AT_ONCE * this.pictureCycles; result; result = this.during(() => this.computer.run(this.chunk))) {
      left -= result.cycles;
      if (result.stop !== "cycles") {
        this.checkStop(result as ReturnType<C["run"]>);
        break;
      }
      if (left <= 0) {
        this.goal = this.computer.goal;
        this.#clock.restart();
        this.#ahead = 0;
        this.running = true;
        this.beforeRunningOn();
        break;
      }
    }
    this.#showStep();
    return result !== undefined;
  }

  #showStep(): void {
    this.afterRunning();
    this.beforeShowingStep();
    this.lookNow();
  }

  /** Run for the time since the last call, then update what is shown. */
  refresh(now: number): void {
    const started = this.#time();
    const wasRunning = this.running;
    this.#listen(now);
    if (wasRunning) {
      let owed = this.#clock.advance(now, this.pace) - this.#ahead;
      while (owed > 0) {
        const cycles = this.#runSome(Math.min(owed, this.chunk));
        owed -= cycles;
        this.#ran += cycles;
        if (!this.running) break;
        if (owed > 0 && this.#time() - started > LONGEST_WORK_MS) {
          this.#lost += owed;
          owed = 0;
        }
      }
      this.#ahead = Math.max(0, -owed);
      if (!this.running) this.hush();
      else if (this.#soundRate > 0) this.sound.play(this.computer.takeSamples());
    }
    this.#measure(now);
    this.everyRefresh(now);
    this.#refreshes++;
    const wait = this.calm ? CALM_UPDATE_MS : 0;
    const due = now - this.#lookedAt >= wait && (!this.#busy || this.#refreshes % 4 === 0);
    const stopped = wasRunning && !this.running;
    // Someone may change the paused machine from the browser's own console.
    const idle = !this.running && now - this.#lookedAt >= STEADY_MS;
    if (stopped || idle || (due && this.running)) this.lookNow(now);
    else this.#paint(false);
    this.#busy = this.#time() - started > BUSY_MS;
  }

  /** Run some cycles of many, and see whether that gave a reason to pause. Returns how many it ran. */
  #runSome(cycles: number): number {
    const result = this.computer.run(cycles);
    this.ranOn(result.cycles);
    this.checkStop(result as ReturnType<C["run"]>);
    this.happened();
    return result.cycles;
  }

  /** Once a second, work out how much of the wanted speed we managed. */
  #measure(now: number): void {
    if (now - this.#measuredAt < 1000) return;
    this.#measuredAt = now;
    const wanted = this.#ran + this.#lost;
    this.actualSpeed = wanted > 0 ? this.#ran / wanted : 1;
    this.#ran = this.#lost = 0;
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
    const share = this.pace / this.realTime;
    const heard = this.running && !this.goal && this.voices.length > 0 && share >= SLOWEST_HEARD;
    const rate = heard ? this.sound.rate(share, now) : 0;
    if (rate === 0) this.hush();
    else if (rate !== this.#soundRate) this.computer.soundRate = this.#soundRate = rate;
  }

  /** Fade out, and drop what isn't played yet. */
  protected hush(): void {
    this.sound.hush();
    // Someone may be collecting samples from the browser's own console. Leave those.
    if (this.#soundRate === 0) return;
    this.computer.soundRate = this.#soundRate = 0;
    this.computer.takeSamples();
  }

  // Watching

  /**
   * Call something after everything that the machine does and everything that is done to it, before
   * it goes on. A step that takes a while counts once, when it ends.
   */
  onHappening(watcher: () => void): () => void {
    this.#watchers.add(watcher);
    return () => this.#watchers.delete(watcher);
  }

  protected happened(): void {
    if (this.goal) return;
    for (const watcher of this.#watchers) untrack(watcher);
  }

  // Showing

  /** Call something on every refresh, and say if the panels are due too. */
  onPaint(painter: (panels: boolean) => void): () => void {
    this.#painters.add(painter);
    // Untracked, so that painting doesn't tie the caller to what it reads.
    untrack(() => painter(true));
    return () => this.#painters.delete(painter);
  }

  protected lookNow(now = this.#lookedAt): void {
    this.takeLook(now - this.#lookedAt);
    this.canGoBack = this.running || this.computer.canGoBack;
    if (this.readable || now - this.#steadyAt >= STEADY_MS) {
      this.steady++;
      this.#steadyAt = now;
    }
    this.#lookedAt = now;
    this.happened();
    this.#paint(true);
  }

  #paint(panels: boolean): void {
    for (const painter of this.#painters) painter(panels);
  }
}
