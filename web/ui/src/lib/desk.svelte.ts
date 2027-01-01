import { readAddress, writeAddress } from "./address";
import { type Chosen, isDosProgram, leftOut, sortOut } from "./dos-files";
import { DOS_PROGRAMS, type Listed } from "./dos-programs";
import type { Machine } from "./machine.svelte";
import type { Page } from "./page.svelte";
import { fetchPc, type PcLaunch, PcMachine, type PcPackage } from "./pc.svelte";
import type { Store } from "./saves";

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
  /** The PC, while that is on. */
  pc: PcMachine | null = $state.raw(null);
  /** What is being fetched for a PC, or nothing. */
  opening = $state("");
  /** Why the last files couldn't be opened, or nothing. */
  problem = $state("");
  /** What to ask before a program can start. */
  question: Question | null = $state.raw(null);
  /** What to do once someone agrees to lose files that a program changed. */
  losing: { files: string[]; then: () => void } | null = $state.raw(null);

  #store: Store | null;
  #fetch: () => Promise<PcPackage>;
  /** Goes up with each thing that someone picks, so that an earlier one that is still coming is dropped. */
  #picks = 0;

  constructor(machine: Machine, page: Page, store: Store | null = null, fetch = fetchPc) {
    this.machine = machine;
    this.page = page;
    this.#store = store;
    this.#fetch = fetch;
  }

  /** The computer that is on. */
  get current(): Machine | PcMachine {
    return this.pc ?? this.machine;
  }

  /** Put the PC away, and go on with the C64 or NES if it was running. Call it when something else has started. */
  showMachine(): void {
    this.#picks++;
    this.opening = "";
    const { pc } = this;
    if (!pc) return;
    this.pc = null;
    pc.free();
    if (!this.machine.running) this.machine.resume();
  }

  /** Do something that puts the PC away, unless it has files that would be lost. Then ask first. */
  leave(then: () => void): void {
    const files = this.pc?.unsaved ?? [];
    if (files.length > 0) this.losing = { files, then };
    else then();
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
      const { programs, files, others } = sortOut(chosen, api.dosName);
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

  /** Nothing changes until the new program is known to run. */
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
      this.question = null;
      this.pc?.free();
      this.machine.pause();
      this.machine.input.releaseAll();
      this.pc = pc;
      return true;
    } catch (error) {
      if (pick === this.#picks) this.problem = messageOf(error);
      return false;
    } finally {
      if (pick === this.#picks) this.opening = "";
    }
  }

  // The page's address

  /** Show what an address such as `#view=play&program=keepers-light` asks for. */
  async open(hash: string): Promise<void> {
    const { program } = readAddress(hash);
    const listed = DOS_PROGRAMS.find(({ id }) => id === program);
    if (listed) {
      this.page.open(hash);
      if (this.pc?.id !== listed.id && !(await this.startListed(listed))) this.machine.problem = this.problem;
      return;
    }
    // An address without a program only chooses a view, and leaves someone's own program alone.
    if (program) this.showMachine();
    this.page.open(hash);
  }

  /** The address that brings someone back here. */
  get address(): string {
    if (!this.pc) return this.page.address;
    return writeAddress({ view: this.page.view, program: this.pc.id });
  }
}

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));
