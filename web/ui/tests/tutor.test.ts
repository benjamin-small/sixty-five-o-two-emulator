import { type Lesson, lessons, programs, readLesson } from "emu6502-wasm";
import { expect, test, vi } from "vitest";
import { Desk } from "../src/lib/desk.svelte";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import type { Store } from "../src/lib/saves";
import { thingNamed } from "../src/lib/things";
import { bundled } from "./bundled";

const LESSON = lessons()[0];
const ADDRESS = "#view=split&program=turnip-patrol&lesson=stop-a-game";

function desk(store: Store | null = null) {
  const machine = new Machine(() => 0, store);
  const page = new Page(machine);
  const made = new Desk(machine, page, store);
  return { desk: made, machine, page, tutor: made.tutor };
}

function storage(): Store & { kept: Map<string, string> } {
  const kept = new Map<string, string>();
  return { kept, getItem: (key) => kept.get(key) ?? null, setItem: (key, text) => void kept.set(key, text) };
}

/** What someone does in each step of the lesson, with the machine and no commands. */
const DO: ((machine: Machine) => void)[] = [
  (machine) => void ((machine.speed = 20_000), machine.hurry(() => false, 1000)),
  (machine) => machine.pause(),
  (machine) => void (machine.toggleBreakpoint(machine.names.find("read_controls")!), machine.resume(), machine.hurry(() => false, 1e6)),
  (machine) => machine.step("instruction"),
  (machine) => void [1, 2, 3, 4].forEach(() => machine.step("cycle")),
  (machine) => machine.back(),
  (machine) => void (machine.toggleBreakpoint(machine.names.find("read_controls")!), (machine.speed = machine.realTime), machine.resume()),
];

test("someone takes the whole lesson, and it is finished", async () => {
  const store = storage();
  const { desk: it, machine, tutor, page } = desk(store);
  expect([tutor.lesson, page.has("lesson")]).toEqual([null, false]);
  await it.startLesson(LESSON);
  expect([tutor.lesson?.id, page.view, page.has("lesson"), machine.running]).toEqual(["stop-a-game", "split", true, true]);
  for (const [index, act] of DO.entries()) {
    expect([tutor.step, tutor.isDone, tutor.isReady]).toEqual([index, false, true]);
    act(machine);
    expect([tutor.isDone, tutor.said], LESSON.steps[index].title).toEqual([true, `Step ${index + 1} is done.`]);
    expect(tutor.finished).toEqual(index === 6 ? ["stop-a-game"] : []);
    tutor.next();
  }
  expect([tutor.step, tutor.isLast]).toEqual([6, true]);
  expect(desk(store).tutor.finished).toEqual(["stop-a-game"]);
  tutor.forget();
  expect(desk(store).tutor.finished).toEqual([]);
  tutor.close();
  expect([tutor.lesson, page.has("lesson"), machine.running]).toEqual([null, false, true]);
});

test("nothing but what the lesson asked for is kept, and nonsense there is no trouble", () => {
  const store = storage();
  store.setItem("emu6502 lessons", '["stop-a-game", "no-such", 7]');
  expect(desk(store).tutor.finished).toEqual(["stop-a-game"]);
  for (const text of ["{", "7", "null"]) {
    store.setItem("emu6502 lessons", text);
    expect(desk(store).tutor.finished).toEqual([]);
  }
  const refuses: Store = { getItem: () => { throw new Error("no"); }, setItem: () => { throw new Error("no"); } };
  expect(desk(refuses).tutor.finished).toEqual([]);
  expect(() => desk(refuses).tutor.forget()).not.toThrow();
});

test("a step that is skipped leaves the machine, and the next can be made ready", async () => {
  const { desk: it, machine, tutor } = desk();
  await it.startLesson(LESSON);
  tutor.next();
  tutor.next();
  tutor.next();
  expect([tutor.step, tutor.isReady, machine.running, machine.breakpoints.length]).toEqual([3, false, true, 0]);
  await it.setUpStep();
  expect([tutor.step, tutor.isReady, tutor.isDone, machine.running]).toEqual([3, true, false, false]);
  expect(machine.look.where).toBe("read_controls");
});

test("slowing it down too far isn't done, as it would never get to the next stop", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON);
  for (const [speed, isDone] of [[1, false], [3000, false], [40_000, false], [20_000, true]] as const) {
    machine.speed = speed;
    machine.hurry(() => false, 10);
    expect(tutor.isDone, `${speed}`).toBe(isDone);
  }
});

test("reading ahead to the end finishes nothing, until someone does the last step", async () => {
  const { desk: it, machine, tutor } = desk();
  await it.startLesson(LESSON);
  for (let step = 1; step < LESSON.steps.length; step++) tutor.next();
  machine.hurry(() => false, 1e5);
  expect([tutor.isLast, tutor.isReady, tutor.isDone, tutor.finished]).toEqual([true, false, false, []]);
  machine.restart();
  machine.hurry(() => false, 1e5);
  expect([tutor.isDone, tutor.finished]).toEqual([false, []]);
  machine.pause();
  expect(tutor.isDone).toBe(false);
  machine.resume();
  expect([tutor.isDone, tutor.finished]).toEqual([true, ["stop-a-game"]]);
});

test("coming back to a fresh game does no step by itself", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON, 6);
  machine.start(bundled("pellet-eater"));
  machine.breakpoints = [];
  machine.speed = machine.realTime;
  machine.start(bundled("turnip-patrol"));
  machine.hurry(() => false, 1e5);
  expect([tutor.isHere, tutor.isDone, tutor.finished]).toEqual([true, false, []]);
});

test("looking back changes nothing, and the step goes on where it was", async () => {
  const { desk: it, machine, tutor, page } = desk();
  page.view = "split";
  await tutor.open(LESSON, 4);
  machine.step("cycle");
  const { cycles } = machine.computer.cpu;
  tutor.previous();
  tutor.previous();
  expect([tutor.step, tutor.pointed, machine.computer.cpu.cycles]).toEqual([2, null, cycles]);
  tutor.next();
  tutor.next();
  expect([tutor.step, tutor.isDone, tutor.pointed]).toEqual([4, false, thingNamed("next")]);
  tutor.previous();
  tutor.previous();
  machine.step("cycle", 3);
  expect([tutor.isDone, tutor.done[4]]).toEqual([false, true]);
  tutor.next();
  tutor.next();
  expect([tutor.step, tutor.isDone]).toEqual([4, true]);
  expect(it.address).toBe(`${ADDRESS}&step=5`);
});

test("a step counts only what was done since it began", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON, 4);
  machine.step("cycle", 3);
  expect(tutor.isDone).toBe(false);
  await tutor.setUp();
  machine.step("cycle", 3);
  expect(tutor.isDone).toBe(false);
  // As many at once as there are is the same as one by one.
  machine.step("cycle");
  expect(tutor.isDone).toBe(true);
});

test("a step that is done again is said again", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON, 1);
  machine.pause();
  expect(tutor.said).toBe("Step 2 is done.");
  await tutor.setUp();
  expect(tutor.said).toBe("");
  machine.pause();
  expect(tutor.said).toBe("Step 2 is done.");
});

test("a step stays done, whatever happens after it", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON, 1);
  machine.pause();
  machine.resume();
  machine.restart();
  expect([tutor.isDone, tutor.step]).toEqual([true, 1]);
});

test("after a restart, the step can still be done", async () => {
  const { machine, tutor } = desk();
  await tutor.open(LESSON, 1);
  machine.restart();
  expect(tutor.isDone).toBe(false);
  machine.pause();
  expect(tutor.isDone).toBe(true);
});

test("a game that someone broke can be set up again", async () => {
  const { desk: it, machine, tutor } = desk();
  await tutor.open(LESSON, 3);
  // 02 locks the processor up.
  machine.changeByte(machine.look.at, 0x02);
  machine.step("instruction", 2);
  expect(machine.lockedUp).toBe(true);
  await it.setUpStep();
  expect([machine.lockedUp, machine.look.instruction]).toEqual([false, "LDA #$FF"]);
  machine.step("instruction");
  expect(tutor.isDone).toBe(true);
});

test("setting up gives up a step over that isn't finished", async () => {
  const { desk: it, machine, tutor } = desk();
  await tutor.open(LESSON, 2);
  machine.runTo(0x0002);
  expect(machine.goal).not.toBe(null);
  await it.setUpStep();
  expect([machine.goal, machine.running, tutor.isDone]).toEqual([null, false, false]);
});

test("only the last of two that are asked for at once is set up", async () => {
  const { tutor, machine } = desk();
  await Promise.all([tutor.open(LESSON, 6), tutor.open(LESSON, 1)]);
  expect([tutor.step, tutor.trying, machine.running, machine.breakpoints.length]).toEqual([1, 1, true, 0]);
});

test("another program runs, and the lesson waits for someone to come back", async () => {
  const { desk: it, machine, tutor } = desk();
  await it.startLesson(LESSON);
  machine.start(bundled("deep-roots"));
  expect([it.isAway, machine.running, machine.title]).toEqual([true, true, "Deep Roots"]);
  machine.speed = 20_000;
  machine.hurry(() => false, 1000);
  expect(tutor.isDone).toBe(false);
  expect(it.address).toBe("#view=split&program=deep-roots&lesson=stop-a-game&step=1");
  await it.setUpStep();
  expect([it.isAway, machine.title, machine.speed]).toEqual([false, "Turnip Patrol", machine.realTime]);
});

test("names that someone gave don't get in the way", async () => {
  const { machine, tutor } = desk(storage());
  const address = machine.names.find("read_controls")!;
  machine.write({ address, bank: null }, { name: "look_at_stick", comment: "" });
  await tutor.open(LESSON, 3);
  expect([machine.look.at, tutor.isDone]).toEqual([address, false]);
  await tutor.open(LESSON, 2);
  machine.toggleBreakpoint(address);
  machine.resume();
  machine.hurry(() => false, 1e6);
  expect(tutor.isDone).toBe(true);
});

test("breakpoints from before are gone, and someone's own are theirs to keep or not", async () => {
  const { machine, tutor } = desk();
  machine.toggleBreakpoint(0x0896);
  await tutor.open(LESSON);
  expect(machine.breakpoints).toEqual([]);
  machine.toggleBreakpoint(0x0896);
  tutor.close();
  expect(machine.breakpoints).toHaveLength(1);
});

// Hints

test("hints come one at a time, and then it shows how", async () => {
  vi.useFakeTimers();
  try {
    const { desk: it, machine, tutor } = desk();
    await tutor.open(LESSON, 2);
    expect(tutor.hints).toBe(0);
    tutor.hint();
    tutor.hint();
    expect(tutor.hints).toBe(LESSON.steps[2].hints.length);
    const shown = it.showStep();
    await vi.advanceTimersByTimeAsync(0);
    expect([tutor.isShowing, tutor.hints, machine.breakpoints.length]).toEqual([true, 2, 0]);
    await vi.advanceTimersByTimeAsync(700);
    expect([machine.breakpoints.length, machine.running]).toEqual([1, false]);
    await vi.advanceTimersByTimeAsync(700);
    expect(machine.running).toBe(true);
    for (let now = 0; machine.running; now += 20) machine.refresh(now);
    await shown;
    expect([tutor.isDone, tutor.isShowing, machine.look.where]).toEqual([true, false, "read_controls"]);
  } finally {
    vi.useRealTimers();
  }
});

test("someone who goes on while it shows how is left alone", async () => {
  vi.useFakeTimers();
  try {
    const { desk: it, machine, tutor } = desk();
    await tutor.open(LESSON, 2);
    const shown = it.showStep();
    await vi.advanceTimersByTimeAsync(0);
    tutor.next();
    await vi.advanceTimersByTimeAsync(5000);
    await shown;
    expect([tutor.step, tutor.isShowing, machine.breakpoints.length]).toEqual([3, false, 0]);
  } finally {
    vi.useRealTimers();
  }
});

// Pointing

test("a step brings what it is about to the front, and marks the first until it is done", async () => {
  const { machine, tutor, page } = desk();
  page.view = "split";
  page.show("graph");
  await tutor.open(LESSON, 2);
  const card = page.layout.body.parts.flatMap((part) => ("parts" in part ? part.parts : part)).find((it) => "panels" in it && it.panels.includes("code"))!;
  expect("panels" in card && page.tab(card)).toBe("code");
  expect(tutor.pointed).toBe(thingNamed("code"));
  await tutor.open(LESSON, 1);
  machine.pause();
  expect(tutor.pointed).toBe(null);
});

test("pointing at what this view lacks goes to the lesson's view", async () => {
  const { tutor, page } = desk();
  await tutor.open(LESSON);
  page.view = "play";
  tutor.point(thingNamed("speed")!);
  expect(page.view).toBe("play");
  tutor.point(thingNamed("registers")!);
  expect([page.view, tutor.pointed, tutor.said]).toEqual(["split", thingNamed("registers"), "Registers is in view and marked."]);
});

test("pointing at a button that only a debugger window has goes to one", async () => {
  const { tutor, page } = desk();
  for (const name of ["back", "over", "out"]) {
    await tutor.open(LESSON);
    page.view = "play";
    tutor.point(thingNamed(name)!);
    expect([page.view, tutor.pointed], name).toEqual(["split", thingNamed(name)]);
  }
});

test("a name shows its routine or its bytes", async () => {
  const { machine, tutor, page } = desk();
  await tutor.open(LESSON, 1);
  tutor.showName("read_controls");
  expect([page.code.line, machine.running, tutor.pointed]).toEqual([machine.names.find("read_controls"), true, thingNamed("code")]);
  tutor.showName("stick");
  expect([page.selected, tutor.pointed]).toEqual([machine.names.find("stick"), thingNamed("memory")]);
});

// The address

test("an address leads to a step, with the machine ready for it", async () => {
  const { desk: it, machine, tutor, page } = desk();
  await it.open(`${ADDRESS}&step=4`);
  expect([tutor.lesson?.id, tutor.step, page.view, machine.look.instruction, machine.running]).toEqual(["stop-a-game", 3, "split", "LDA #$FF", false]);
  expect(it.address).toBe(`${ADDRESS}&step=4`);
  // The same one again changes nothing but the view.
  machine.step("instruction");
  await it.open(it.address.replace("split", "inside"));
  expect([page.view, tutor.isDone]).toEqual(["inside", true]);
});

test.each([
  ["#lesson=stop-a-game", "stop-a-game", 0, "split", "turnip-patrol"],
  ["#view=play&lesson=stop-a-game&step=99", "stop-a-game", 6, "play", "turnip-patrol"],
  ["#lesson=stop-a-game&step=x", "stop-a-game", 0, "split", "turnip-patrol"],
  ["#view=inside&program=koi-pond&lesson=no-such&step=2", undefined, 0, "inside", "koi-pond"],
  ["#lesson=constructor", undefined, 0, "play", "turnip-patrol"],
  ["#view=inside&program=koi-pond&lesson=stop-a-game&step=2", "stop-a-game", 1, "inside", "koi-pond"],
])("%s", async (hash, id, step, view, program) => {
  const { desk: it, machine, tutor, page } = desk();
  await it.open(hash);
  expect([tutor.lesson?.id, tutor.step, page.view, machine.program?.id]).toEqual([id, step, view, program]);
});

test("an address without a lesson ends it, but one with only a view doesn't", async () => {
  const { desk: it, tutor, page } = desk();
  await it.startLesson(LESSON);
  await it.open("#view=inside");
  expect([tutor.lesson?.id, page.view]).toEqual(["stop-a-game", "inside"]);
  await it.open("#view=play&program=turnip-patrol");
  expect(tutor.lesson).toBe(null);
});

// What someone saved

/** A lesson about a cartridge with a battery. */
const ROOTS: Lesson = readLesson("# Roots\n\n```lesson\nid: roots\nprogram: deep-roots\nview: split\nminutes: 1\nstart: paused\n```\n\nHello.\n\n## One\n\nGo.\n\n```step\ndo: continue\ndone: running\n```\n\nGood.\n");

test("a lesson starts with nothing saved, and leaves what someone had", async () => {
  const store = storage();
  const { desk: it, machine } = desk(store);
  const roots = programs().find(({ id }) => id === "deep-roots")!;
  machine.start(roots);
  const empty = machine.nes!.savedMemory()!;
  machine.nes!.poke(0x6000, 0x5a);
  machine.nes!.poke(0x6001, 0xa5);
  const mine = machine.nes!.savedMemory()!;
  await it.startLesson(ROOTS);
  const kept = new Map(store.kept);
  expect([machine.running, machine.keepsMemory, Array.from(machine.nes!.savedMemory()!.slice(0, 2))]).toEqual([false, null, Array.from(empty.slice(0, 2))]);
  machine.nes!.poke(0x6000, 0x11);
  machine.keepMemory();
  machine.restart();
  expect(machine.nes!.peek(0x6000)).toBe(0x11);
  await it.setUpStep();
  expect(machine.nes!.peek(0x6000)).toBe(empty[0]);
  store.kept.delete("emu6502 lessons");
  expect(store.kept).toEqual(kept);
  machine.start(roots);
  expect(machine.nes!.savedMemory()).toEqual(mine);
});
