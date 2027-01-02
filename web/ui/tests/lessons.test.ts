import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { type Lesson, type LessonSpan, lessons, programs, readLesson } from "emu6502-wasm";
import { describe, expect, test } from "vitest";
import { START } from "../src/lib/listing";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import { thingCalled, thingNamed, THINGS } from "../src/lib/things";
import { Tutor } from "../src/lib/tutor.svelte";
import { VIEWS } from "../src/lib/views";

const FOLDER = "../../crates/lessons/text";
const MOST_STEPS = 8;
/** How long only pressing Resume must not do a step, in seconds on the emulated computer. */
const WAITING = 30;

function start() {
  const machine = new Machine(() => 0);
  return { machine, tutor: new Tutor(machine, new Page(machine)) };
}

/** Everything that a machine is, near enough, to see whether two are the same. */
function stateOf({ computer, breakpoints, running, speed }: Machine): string {
  const memory = Array.from({ length: 0x10000 }, (_, address) => computer.peek(address));
  return JSON.stringify([computer.cpu, memory, breakpoints, running, speed]);
}

/** Press Resume, and nothing else, for as long as `WAITING`. */
function onlyResume(machine: Machine) {
  const end = machine.computer.cpu.cycles + WAITING * machine.realTime;
  while (machine.computer.cpu.cycles < end && !machine.lockedUp) {
    if (!machine.running) machine.resume();
    machine.hurry(() => false, end - machine.computer.cpu.cycles);
  }
}

/** Every instruction there is in what runs. */
function instructionsOf({ computer }: Machine): Set<string> {
  const kinds = computer.findCode();
  const texts = new Set<string>();
  for (let address = 0; address < kinds.length; address++) {
    if (kinds[address] === START) texts.add(computer.disassemble(address, 1)[0].text);
  }
  return texts;
}

const headings = (path: string) =>
  readFileSync(path, "utf8").split("\n").filter((line) => line.startsWith("#"))
    .map((line) => line.replace(/^#+ /, "").toLowerCase().replace(/[^\w\s-]/g, "").replace(/\s/g, "-"));

/** What is wrong with the words of a lesson, without playing it. */
function misprints(lesson: Lesson): string[] {
  const { machine, tutor } = start();
  const program = programs().find(({ id }) => id === lesson.program);
  if (!program) return [`there is no program called ${lesson.program}`];
  machine.startForLesson(program, true);
  const instructions = instructionsOf(machine);
  const wrong: string[] = [];
  if (!Object.hasOwn(VIEWS, lesson.view)) wrong.push(`there is no view called ${lesson.view}`);
  if (lesson.steps.length > MOST_STEPS) wrong.push(`it has ${lesson.steps.length} steps`);
  const check = (span: LessonSpan) => {
    if (span.kind === "bold" && !thingCalled(span.text)) wrong.push(`nothing on the page is called ${span.text}`);
    if (span.kind === "code" && !tutor.locate(span.text) && !instructions.has(span.text)) wrong.push(`${span.text} isn't in the program`);
    if (span.kind !== "link" || span.to.startsWith("https://")) return;
    const [path, part] = resolve(FOLDER, span.to).split("#");
    if (!existsSync(path) || (part && !headings(path).includes(part))) wrong.push(`${span.to} leads nowhere`);
  };
  lesson.intro.flat().forEach(check);
  for (const { title, task, hints, after, show, commands, done } of lesson.steps) {
    [task, hints, after].flat(2).forEach(check);
    for (const name of show) if (!thingNamed(name)) wrong.push(`there is nothing called ${name} to show`);
    if (commands.length === 0 || done.length === 0) wrong.push(`there is nothing to do in ${title}`);
  }
  return wrong;
}

/** What goes wrong when someone takes a lesson that had been running for so many seconds. */
async function troubles(lesson: Lesson, seconds = 0): Promise<string[]> {
  const { machine, tutor } = start();
  const wrong: string[] = [];
  try {
    await tutor.open(lesson);
    if (seconds > 0) machine.hurry(() => false, Math.round(seconds * machine.realTime));
    for (const step of lesson.steps) {
      if (tutor.isDone) wrong.push(`${step.title} is done before anyone does it`);
      await tutor.perform(step);
      if (!tutor.isDone) wrong.push(`${step.title} isn't done by its commands`);
      tutor.next();
    }
  } catch (error) {
    wrong.push((error as Error).message);
  }
  return wrong;
}

/** What goes wrong when someone has a step set up, and only waits. */
async function troublesWith(lesson: Lesson, index: number): Promise<string[]> {
  const { machine, tutor } = start();
  const wrong: string[] = [];
  const { title, waits } = lesson.steps[index];
  await tutor.open(lesson, index);
  const before = stateOf(machine);
  await tutor.setUp();
  if (stateOf(machine) !== before) wrong.push(`setting up ${title} again leads somewhere else`);
  if (waits) return wrong;
  onlyResume(machine);
  if (tutor.isDone) wrong.push(`${title} is done by only pressing Resume`);
  return wrong;
}

describe.each(lessons())("$id", (lesson) => {
  test("says nothing that isn't so", () => expect(misprints(lesson)).toEqual([]));

  // One that is already running can be at any moment.
  const moments = lesson.startsPaused ? [0] : Array.from({ length: 10 }, (_, index) => index * 0.37);
  test.each(moments)("can be taken after %d seconds", async (seconds) => expect(await troubles(lesson, seconds)).toEqual([]));

  test.each(lesson.steps.map(({ title }, index) => [title, index] as const))("%s waits for someone to do it", async (_, index) => {
    expect(await troublesWith(lesson, index)).toEqual([]);
  }, 60_000);
});

// Every way that a lesson can go wrong is found.

const FIRST = readFileSync(`${FOLDER}/stop-a-game.md`, "utf8");

/** The first lesson, with something else in place of some of it. */
function changed(what: string, into: string): Lesson {
  expect(FIRST).toContain(what);
  return readLesson(FIRST.replaceAll(what, into));
}

test.each([
  ["program: turnip-patrol", "program: turnip-control", "there is no program called turnip-control"],
  ["view: split", "view: sideways", "there is no view called sideways"],
  ["**Pause here**", "**Stop here**", "nothing on the page is called Stop here"],
  ["`read_controls`", "`read_control`", "read_control isn't in the program"],
  ["`STA $DC00`", "`STA $DC0F`", "STA $DC0F isn't in the program"],
  ["show: next", "show: text", "there is nothing called text to show"],
  ["debugging.md", "debuging.md", "../../../docs/debuging.md leads nowhere"],
  ["debugging.md", "debugging.md#nowhere", "../../../docs/debugging.md#nowhere leads nowhere"],
])("a lesson with %j as %j is found", (what, into, problem) => {
  expect(misprints(changed(what, into))).toContain(problem);
});

test.each([
  ["do: break read_controls", "do: break read_control", "read_control"],
  ["do: pause", "do: wait", "There is no command called wait."],
  ["do: tick 4", "do: tick 3", "Smaller still isn't done by its commands"],
  ["done: paused\n", "done: running\n", "Stop it is done before anyone does it"],
])("a lesson with %j as %j can't be taken", async (what, into, problem) => {
  expect((await troubles(changed(what, into))).join("\n")).toContain(problem);
});

test("a step that does itself is found", async () => {
  const lesson = changed("done: went back", "done: paused at read_controls");
  expect(await troublesWith(lesson, 5)).toEqual(["Go back is done by only pressing Resume"]);
});

test("no two things on the page have the same word", () => {
  const words = Object.values(THINGS).flatMap(({ words }) => words);
  expect(new Set(words).size).toBe(words.length);
});

test("the guide to writing one names everything there is to point to", () => {
  const guide = readFileSync("../../docs/lessons.md", "utf8");
  const [, part] = guide.split("## Things to point to\n\n");
  const names = Array.from(part.split("\n\n")[0].matchAll(/`([^`]+)`/g), ([, name]) => name);
  expect(names).toEqual(Object.keys(THINGS));
});
