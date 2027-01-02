import { Attempt, type Lesson, type LessonStep, lessons, programs, type Spot } from "emu6502-wasm";
import { commands } from "./console";
import type { Machine } from "./machine.svelte";
import type { Place } from "./names";
import type { Page } from "./page.svelte";
import type { Store } from "./saves";
import { type Thing, thingNamed } from "./things";
import type { ViewId } from "./views";

/** What the browser's storage has the finished lessons under. */
const KEY = "emu6502 lessons";
/** How long setting up waits for one step to be done, in seconds on the emulated computer. */
const MOST_SECONDS = 60;
/** How long "Show me" waits before each thing it does, so that people can see them one by one. */
const SHOW_MS = 700;
/** How long it waits for what it did to have an end, by a real clock. */
const MOST_MS = 20_000;

/**
 * Takes someone through a lesson: which step is showing, whether it is done, and how to get the
 * machine ready for it. It looks at the machine, never at what was clicked, and keeps nobody
 * from doing something else.
 */
export class Tutor {
  /** Every lesson, in the order to take them. */
  readonly lessons: Lesson[] = lessons();
  /** The one that someone is taking. */
  lesson: Lesson | null = $state.raw(null);
  /** The step that shows, counted from 0. */
  step = $state(0);
  /** The step that the machine is at. Looking back at an earlier one changes nothing. */
  trying = $state(0);
  /** Which steps are done. */
  done: boolean[] = $state.raw([]);
  /** How many hints someone has asked for. */
  hints = $state(0);
  /** Whether the machine was made ready for this step, by doing those before it or by setting it up. */
  isReady = $state(true);
  /** Whether "Show me" is busy. */
  isShowing = $state(false);
  /** What a step or someone points to, until the step is done. */
  pointed: Thing | null = $state.raw(null);
  /** Goes up when someone asks where something is, so that the page goes there. */
  asked = $state(0);
  /** What just happened, for those who can't see it. */
  said = $state("");
  /** The ids of the lessons that were finished in this browser. */
  finished: string[] = $state.raw([]);

  readonly #machine: Machine;
  readonly #page: Page;
  readonly #store: Store | null;
  #attempt: Attempt | null = null;
  /** The computer that the attempt is about. Another one means that the program started again. */
  #tried: object | null = null;
  /** Whether what the step asks for has to stop being so first, as nobody did it here. */
  #isSoAnyway = false;
  /** Goes up whenever the machine is set up, so that an earlier one that isn't finished gives up. */
  #turn = 0;

  constructor(machine: Machine, page: Page, store: Store | null = null) {
    this.#machine = machine;
    this.#page = page;
    this.#store = store;
    this.takeKept(null);
    machine.onHappening(() => this.#look());
  }

  find(id: string | null): Lesson | null {
    return this.lessons.find((lesson) => lesson.id === id) ?? null;
  }

  /** Whether the program that the lesson is about is on. */
  get isHere(): boolean {
    return this.lesson !== null && this.#page.isOn(this.#machine) && this.#machine.program?.id === this.lesson.program;
  }

  /** Whether the step that shows is done. */
  get isDone(): boolean {
    return this.done[this.step] ?? false;
  }

  get isLast(): boolean {
    return this.lesson !== null && this.step === this.lesson.steps.length - 1;
  }

  // Going through it

  /** Show a step of a lesson. Unless it should wait, get the machine ready for it too. */
  async open(lesson: Lesson, step = 0, waits = false): Promise<void> {
    this.#turn++;
    this.lesson = lesson;
    this.#page.hasLesson = true;
    this.done = lesson.steps.map(() => false);
    this.#show(Math.min(Math.max(step, 0), lesson.steps.length - 1));
    this.trying = this.step;
    this.#attempt = null;
    this.#page.show("lesson");
    if (!waits) await this.setUp();
  }

  close(): void {
    this.#turn++;
    this.lesson = null;
    this.#page.hasLesson = false;
    this.#attempt = null;
    this.pointed = null;
    this.isShowing = false;
  }

  /** Go on, whether the step is done or not. */
  next(): void {
    if (!this.lesson || this.isLast) return;
    const isNew = this.step === this.trying;
    const wasDone = this.isDone;
    this.#show(this.step + 1);
    if (!isNew) {
      // Back where they were
      if (this.step === this.trying && !this.isDone) this.#mark();
      return;
    }
    this.#turn++;
    this.isShowing = false;
    this.trying = this.step;
    this.isReady = wasDone && this.isHere;
    this.#begin();
  }

  /** Read the step before this one again. The machine stays as it is. */
  previous(): void {
    if (this.step > 0) this.#show(this.step - 1);
  }

  #show(step: number): void {
    this.step = step;
    this.hints = 0;
    this.pointed = null;
  }

  /** Try the step that shows, from how things are now. */
  #begin(): void {
    const { show } = this.lesson!.steps[this.step];
    for (const name of show) {
      const thing = thingNamed(name);
      if (thing) this.#page.show(thing.panel);
    }
    this.#mark();
    this.said = "";
    this.done = this.done.with(this.step, false);
    this.#try(!this.isReady);
    this.#look();
  }

  /** Watch the machine from now on, for the step that it is at. */
  #try(isSoAnyway: boolean): void {
    this.#attempt?.free();
    this.#attempt = new Attempt(this.lesson!.steps[this.trying].done);
    this.#tried = this.#machine.computer;
    this.#isSoAnyway = isSoAnyway;
  }

  /** Point to what the step that shows is about. */
  #mark(): void {
    this.pointed = thingNamed(this.lesson!.steps[this.step].show[0] ?? "");
  }

  /** See whether the step is done. */
  #look(): void {
    const { lesson } = this;
    if (!lesson || !this.#attempt || this.#attempt.done || !this.isHere) return;
    // A program that has just started may be as the step wants it, without anyone doing it.
    if (this.#tried !== this.#machine.computer) this.#try(true);
    if (this.#isSoAnyway) {
      const now = new Attempt(lesson.steps[this.trying].done);
      this.#isSoAnyway = this.#judge(now);
      now.free();
      if (this.#isSoAnyway) return;
    }
    if (!this.#judge(this.#attempt)) return;
    this.done = this.done.with(this.trying, true);
    if (this.step === this.trying) this.pointed = null;
    this.said = `Step ${this.trying + 1} is done.`;
    if (this.trying === lesson.steps.length - 1) this.#finish(lesson.id);
  }

  #judge(attempt: Attempt): boolean {
    const { running, speed, realTime: realSpeed } = this.#machine;
    // While someone looks at another bank, this goes by the one that the program chose.
    return this.#machine.asItRuns(() => this.#machine.computer.judge(attempt, { running, speed, realSpeed }, (name) => this.#spot(name)));
  }

  /** Where something in the program is. Someone may have given it another name since. */
  locate(name: string): Place | null {
    const { names } = this.#machine;
    return names.locate(name) ?? names.with([]).locate(name);
  }

  #spot(name: string): Spot | null {
    const { names } = this.#machine;
    const place = this.locate(name);
    if (!place) return null;
    const { address: first, bank } = place;
    if (!names.isShowing(place)) return { first, last: first, bank };
    const isCode = names.label(first)?.code ?? false;
    return { first, last: isCode ? (names.routineAt(first)?.last ?? first) : first + names.sizeOf(first) - 1, bank };
  }

  // Getting the machine ready

  /**
   * Start the program again, and do all the steps before this one as fast as that goes. It always
   * leads to the same place.
   */
  async setUp(): Promise<void> {
    const { lesson, step } = this;
    if (!lesson) return;
    const turn = ++this.#turn;
    this.#attempt = null;
    this.isShowing = false;
    this.hints = 0;
    this.#machine.startForLesson(programs().find(({ id }) => id === lesson.program)!, lesson.startsPaused);
    for (const before of lesson.steps.slice(0, step)) {
      await this.perform(before);
      if (turn !== this.#turn) return;
    }
    this.trying = step;
    this.isReady = true;
    this.#begin();
  }

  /** Do a step as fast as that goes, unless something else is started in the meantime. */
  async perform({ commands: lines, done }: LessonStep): Promise<void> {
    const machine = this.#machine;
    const turn = this.#turn;
    const attempt = new Attempt(done);
    const isDone = () => attempt.done || this.#judge(attempt);
    const stop = machine.onHappening(() => void isDone());
    try {
      isDone();
      for (const line of lines) {
        await this.#command(line);
        if (turn !== this.#turn) return;
        // What takes a while has to end before the next line can go on from there.
        if (machine.running && (machine.goal || line === lines.at(-1) || line.startsWith("continue"))) {
          machine.hurry(isDone, MOST_SECONDS * machine.realTime);
        }
      }
    } finally {
      stop();
      attempt.free();
    }
  }

  /** Carry out a command of the console's, as if someone had typed it there. */
  async #command(line: string): Promise<void> {
    const machine = this.#machine;
    const [name, ...words] = line.split(/\s+/);
    const command = commands(machine).find((it) => it.name === name || it.short === name);
    if (!command) throw new Error(`There is no command called ${name}.`);
    await command.run(words.map((word) => this.#asAddress(word)), { say() {}, signal: new AbortController().signal });
  }

  /** A name that someone changed still means the same place here. */
  #asAddress(word: string): string {
    const { names } = this.#machine;
    if (names.locate(word)) return word;
    const place = names.with([]).locate(word);
    if (!place) return word;
    return `${place.bank === null ? "" : `${place.bank}:`}${place.address.toString(16)}`;
  }

  // Help

  /** Give one more hint. */
  hint(): void {
    this.hints++;
  }

  /** Do the step on the page, one thing at a time. It starts from where the step does. */
  async showMe(): Promise<void> {
    const { lesson, step } = this;
    if (!lesson) return;
    const { hints } = this;
    await this.setUp();
    if (this.lesson !== lesson || this.step !== step || this.trying !== step) return;
    this.hints = hints;
    this.isShowing = true;
    const turn = this.#turn;
    for (const line of lesson.steps[step].commands) {
      await new Promise((next) => setTimeout(next, SHOW_MS));
      if (turn !== this.#turn) return;
      await this.#command(line);
      if (line.startsWith("continue") || this.#machine.goal) await this.#stopped(turn);
      if (turn !== this.#turn) return;
    }
    this.isShowing = false;
  }

  /** Wait until the machine pauses, or the step is done, or it has taken too long. */
  #stopped(turn: number): Promise<void> {
    return new Promise((end) => {
      const isOver = () => !this.#machine.running || this.done[this.trying] || turn !== this.#turn;
      const finish = () => {
        clearTimeout(late);
        stop();
        end();
      };
      const late = setTimeout(finish, MOST_MS);
      const stop = this.#machine.onHappening(() => isOver() && finish());
      if (isOver()) finish();
    });
  }

  /** Bring something into view and mark it. If this view doesn't have it, the lesson's does. */
  point(thing: Thing): void {
    const { lesson } = this;
    if (!this.#has(thing) && lesson) this.#page.view = lesson.view as ViewId;
    this.#page.show(thing.panel);
    this.pointed = thing;
    this.asked++;
    const name = thing.words[0];
    this.said = this.#has(thing) ? `${name} is in view and marked.` : `${name} isn't here now.`;
  }

  /** Whether this view has it. */
  #has({ panel, inWindow }: Thing): boolean {
    return this.#page.has(panel) && (!inWindow || this.#page.layout.isWindow);
  }

  /** Show a routine in the code, or a variable in memory. */
  showName(name: string): void {
    const place = this.locate(name);
    if (!place) return;
    const isCode = this.#machine.names.everything.some((it) => it.address === place.address && it.code) || this.#machine.names.with([]).given(place.address, place.bank)?.code;
    this.point(thingNamed(isCode ? "code" : "memory")!);
    if (isCode) this.#page.goToCode(place.address, place.bank);
    else this.#page.showByte(place.address);
    this.said = `${name} is in view.`;
  }

  // What was finished

  #finish(id: string): void {
    if (!this.finished.includes(id)) this.#keep([...this.finished, id]);
  }

  /** Forget which lessons were finished. */
  forget(): void {
    this.#keep([]);
  }

  #keep(ids: string[]): void {
    this.finished = ids;
    try {
      this.#store?.setItem(KEY, JSON.stringify(ids));
    } catch {
      // It is still there until the page closes.
    }
  }

  /** Take what is kept under a key, as another of the browser's tabs may have changed it, or with null, all there is. */
  takeKept(key: string | null): void {
    if (key !== null && key !== KEY) return;
    try {
      const ids: unknown = JSON.parse(this.#store?.getItem(KEY) || "[]");
      this.finished = Array.isArray(ids) ? ids.filter((id) => this.find(id)) : [];
    } catch {
      // Whatever is there, it isn't ours, or the browser won't say.
      this.finished = [];
    }
  }
}
