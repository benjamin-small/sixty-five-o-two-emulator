import type { Lesson } from "emu6502-wasm";
import { readAddress, writeAddress } from "./address";
import { type Chosen, clashing, isDosProgram, leftOut, sortOut } from "./dos-files";
import { DOS_PROGRAMS, type Listed } from "./dos-programs";
import type { Machine } from "./machine.svelte";
import type { Page } from "./page.svelte";
import { fetchPc, type PcLaunch, PcMachine, type PcPackage } from "./pc.svelte";
import type { Store } from "./saves";
import { Tutor } from "./tutor.svelte";
import type { ViewId } from "./views";

/** Files with more than one program among them, until someone says which to start. */
export interface Question {
  programs: string[];
  files: { name: string; file: File }[];
  note: string;
}

/**
 * Which computer is on. The C64 or NES is always there, and waits while a PC is on. Each DOS
 * program gets a PC of its own, which goes when something else starts.
 */
export class Desk {
  readonly machine: Machine;
  readonly page: Page;
  readonly tutor: Tutor;
  /** The PC, while that is on. */
  pc: PcMachine | null = $state.raw(null);
  /** What is being fetched for a PC, or nothing. */
  opening = $state("");
  /** Why the last files couldn't be opened, or nothing. */
  problem = $state("");
  /** What to ask before a program can start. */
  question: Question | null = $state.raw(null);
  /** Files that a program changed and that would be lost, until someone says whether that is fine. */
  losing: { files: string[]; answer: (mayGo: boolean) => void } | null = $state.raw(null);

  #store: Store | null;
  #fetch: () => Promise<PcPackage>;
  /** Goes up with each thing that someone picks, so that an earlier one that is still coming is dropped. */
  #picks = 0;

  constructor(machine: Machine, page: Page, store: Store | null = null, fetch = fetchPc) {
    this.machine = machine;
    this.page = page;
    this.tutor = new Tutor(machine, page, store);
    this.#store = store;
    this.#fetch = fetch;
  }

  /** The computer that is on. */
  get current(): Machine | PcMachine {
    return this.pc ?? this.machine;
  }

  /** Put the PC away, and go on with the C64 or NES. */
  showMachine(): void {
    this.#picks++;
    this.opening = "";
    this.losing?.answer(false);
    const { pc } = this;
    if (!pc) return;
    this.page.turnOn(this.machine);
    this.pc = null;
    pc.free();
    if (!this.machine.running) this.machine.resume();
  }

  /**
   * Whether the PC can be put away. If it has files that would be lost, this asks first, and the
   * PC waits for the answer so that it can't save anything more. Call it just before the PC goes.
   */
  mayLeave(): Promise<boolean> {
    this.losing?.answer(false);
    const { pc } = this;
    const files = pc?.unsaved ?? [];
    if (!pc || files.length === 0) return Promise.resolve(true);
    const wasRunning = pc.running;
    pc.pause();
    return new Promise((done) => {
      const answer = (mayGo: boolean) => {
        this.losing = null;
        if (!mayGo && wasRunning) pc.resume();
        done(mayGo);
      };
      this.losing = { files, answer };
    });
  }

  /** Start a C64 program or an NES cartridge, in place of a PC if one is on. Returns whether it has started. */
  async openFile(file: File): Promise<boolean> {
    this.problem = "";
    const { pc } = this;
    const wasRunning = pc?.running;
    if (!(await this.mayLeave())) return false;
    // It can't save anything while the file is read.
    pc?.pause();
    if (await this.machine.openFile(file)) {
      this.showMachine();
      return true;
    }
    this.problem = this.machine.problem;
    if (wasRunning && pc === this.pc) pc?.resume();
    return false;
  }

  // Starting a DOS program

  /** Start one that comes with the page. */
  async startListed(listed: Listed): Promise<boolean> {
    return this.#open(listed.title, async (api) => {
      const program = api.dosPrograms().find(({ id }) => id === listed.id)!;
      return { title: listed.title, id: listed.id, program: { name: program.name, bytes: program.file }, files: [] };
    });
  }

  /** Whether files are for a PC, by their names. */
  static isForPc(chosen: Chosen[]): boolean {
    return chosen.length > 1 || chosen.some(({ path, file }) => path.includes("/") || isDosProgram(file.name));
  }

  /**
   * Start the program among someone's files. If there are several, that only asks which.
   * Returns whether one has started.
   */
  async openFiles(chosen: Chosen[]): Promise<boolean> {
    return this.#open(chosen.length === 1 ? chosen[0].file.name : "your files", async (api) => {
      const { programs, files, others, clashes } = sortOut(chosen, api.dosName);
      if (clashes.length > 0) throw new Error(clashing(clashes));
      const note = leftOut(others);
      if (programs.length === 0) {
        const named = others.some(isDosProgram) ? ` ${note}` : "";
        throw new Error(`There is no DOS program in ${chosen.length === 1 ? chosen[0].file.name : "these files"}. Choose a .COM or .EXE file, with any files it needs.${named}`);
      }
      if (programs.length > 1) {
        this.question = { programs, files, note };
        return null;
      }
      return this.#launch(programs[0], files, note);
    });
  }

  /** Answer which program to start. */
  async choose(name: string): Promise<boolean> {
    const { question } = this;
    if (!question) return false;
    return this.#open(name, () => this.#launch(name, question.files, question.note));
  }

  async #launch(name: string, files: Question["files"], note: string): Promise<PcLaunch & { note: string }> {
    const read = await Promise.all(files.map(async ({ name, file }) => ({ name, bytes: new Uint8Array(await file.arrayBuffer()) })));
    return { title: name, program: read.find((it) => it.name === name)!, files: read, note };
  }

  /** Nothing changes until the new program is known to run, and someone agrees to lose what would be lost. */
  async #open(title: string, prepare: (api: PcPackage) => Promise<(PcLaunch & { note?: string }) | null>): Promise<boolean> {
    const pick = ++this.#picks;
    this.problem = "";
    this.opening = title;
    try {
      const api = await this.#fetch().catch(() => {
        throw new Error("The PC couldn't be downloaded. Check your connection, and try again.");
      });
      const launch = await prepare(api);
      if (!launch || pick !== this.#picks) return false;
      let pc: PcMachine;
      try {
        pc = new PcMachine(api, launch, undefined, this.#store, this.machine.sound);
      } catch (error) {
        throw new Error(`${launch.program.name} can't run here: ${messageOf(error)}.`);
      }
      pc.note = launch.note ?? "";
      pc.calm = this.machine.calm;
      if (!(await this.mayLeave()) || pick !== this.#picks) {
        pc.free();
        return false;
      }
      this.question = null;
      const last = this.pc;
      // First, so that a lesson doesn't take this for someone's own pause.
      this.page.turnOn(pc);
      this.machine.pause();
      this.machine.input.releaseAll();
      this.pc = pc;
      last?.free();
      return true;
    } catch (error) {
      if (pick === this.#picks) this.problem = messageOf(error);
      return false;
    } finally {
      if (pick === this.#picks) this.opening = "";
    }
  }

  // Lessons

  /** Whether the program that the open lesson is about isn't on. */
  get isAway(): boolean {
    return this.tutor.lesson !== null && !this.tutor.isHere;
  }

  /** Take a lesson from its first step. Returns whether it has started. */
  async startLesson(lesson: Lesson): Promise<boolean> {
    return this.#teach(() => {
      this.page.view = lesson.view as ViewId;
      return this.tutor.open(lesson);
    });
  }

  /** Get the machine ready for the step that shows, whatever is on now. */
  async setUpStep(): Promise<boolean> {
    return this.#teach(() => this.tutor.setUp());
  }

  /** Do that step, whatever is on now. */
  async showStep(): Promise<boolean> {
    return this.#teach(() => this.tutor.showMe());
  }

  async #teach(act: () => Promise<void>): Promise<boolean> {
    if (!(await this.mayLeave())) return false;
    this.showMachine();
    await act();
    return true;
  }

  // The page's address

  /** Show what an address such as `#view=play&program=keepers-light` asks for. */
  async open(hash: string): Promise<void> {
    const place = readAddress(hash);
    const { program } = place;
    const lesson = this.tutor.find(place.lesson ?? null);
    if (lesson && (program ?? lesson.program) === lesson.program) return this.#openLesson(lesson, place.step! - 1, hash);
    // With another program, it waits for someone to go back to it.
    if (lesson) void this.tutor.open(lesson, place.step! - 1, true);
    else if (program) this.tutor.close();
    const listed = DOS_PROGRAMS.find(({ id }) => id === program);
    if (listed) {
      this.page.open(hash);
      if (this.pc?.id !== listed.id && !(await this.startListed(listed))) this.machine.problem = this.problem;
      return;
    }
    // An address without a program only chooses a view, and leaves someone's own program alone.
    if (program) {
      if (this.pc && !(await this.mayLeave())) return;
      this.showMachine();
    }
    this.page.open(hash);
  }

  async #openLesson(lesson: Lesson, step: number, hash: string): Promise<void> {
    const { tutor, page } = this;
    const last = Math.min(step, lesson.steps.length - 1);
    const isOpen = tutor.lesson === lesson && tutor.step === last && !this.isAway;
    if (!isOpen && this.pc && !(await this.mayLeave())) return;
    this.showMachine();
    page.open(hash);
    if (!new URLSearchParams(hash.replace(/^#/, "")).has("view")) page.view = lesson.view as ViewId;
    if (!isOpen) await tutor.open(lesson, step);
  }

  /** The address that brings someone back here. */
  get address(): string {
    const { lesson, step } = this.tutor;
    return writeAddress({ ...this.page.whereabouts, ...(lesson ? { lesson: lesson.id, step: step + 1 } : {}) });
  }
}

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));
