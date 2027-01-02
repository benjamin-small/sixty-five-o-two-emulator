import { lessons } from "emu6502-wasm";
import * as api from "emu6502-wasm-pc";
import { expect, test } from "vitest";
import { Desk } from "../src/lib/desk.svelte";
import { DOS_PROGRAMS } from "../src/lib/dos-programs";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";

const LOOP = [0xeb, 0xfe];
const chosen = (path: string, ...bytes: number[]) => ({ path, file: new File([Uint8Array.from(bytes)], path.split("/").at(-1)!) });

function desk(fetch = async () => api) {
  let fetched = 0;
  const machine = new Machine(() => 0);
  const made = new Desk(machine, new Page(machine), null, () => (fetched++, fetch()));
  return { desk: made, machine, fetched: () => fetched };
}

test("doesn't fetch the PC for anything else", async () => {
  const { desk: it, fetched } = desk();
  await it.open("#view=split&program=pellet-eater");
  await it.open("#view=play");
  expect([fetched(), it.pc]).toEqual([0, null]);
});

test("a DOS program pauses the other computer, and that one goes on afterwards", async () => {
  const { desk: it, machine } = desk();
  expect(await it.startListed(DOS_PROGRAMS[0])).toBe(true);
  expect([machine.running, it.current.title, it.pc?.running]).toEqual([false, "Keeper's Light", true]);
  it.showMachine();
  expect([machine.running, it.pc, it.current]).toEqual([true, null, machine]);
});

test("a DOS program does no step of a lesson, and the lesson goes on afterwards", async () => {
  const { desk: it, machine } = desk();
  const { tutor } = it;
  await tutor.open(lessons()[0], 1);
  expect(await it.startListed(DOS_PROGRAMS[0])).toBe(true);
  expect([machine.running, it.isAway, tutor.isHere, tutor.isDone, tutor.said]).toEqual([false, true, false, false, ""]);
  it.showMachine();
  expect([machine.running, it.isAway, tutor.isDone]).toEqual([true, false, false]);
  machine.pause();
  expect(tutor.isDone).toBe(true);
});

test("an address leads to a DOS program and away from it", async () => {
  const { desk: it, machine } = desk();
  await it.open("#view=inside&program=keepers-light");
  expect(it.pc?.id).toBe("keepers-light");
  expect(it.address).toBe("#view=inside&program=keepers-light");
  const { pc } = it;
  await it.open("#view=play&program=keepers-light");
  expect(it.pc).toBe(pc);
  await it.open("#view=play&program=pellet-eater");
  expect([it.pc, machine.program?.id]).toEqual([null, "pellet-eater"]);
});

test("one program among several files starts, and finds the others", async () => {
  const { desk: it } = desk();
  expect(await it.openFiles([chosen("game/level.dat", 1, 2), chosen("game/go.com", ...LOOP), chosen("game/long file name.txt", 1)])).toBe(true);
  expect(it.pc!.files.map(({ name }) => name)).toEqual(["GO.COM", "LEVEL.DAT"]);
  expect(it.pc!.note).toContain("long file name.txt");
  expect(it.address).toBe("#view=play");
});

test("several programs lead to a question, and its answer starts one", async () => {
  const { desk: it } = desk();
  expect(await it.openFiles([chosen("setup.exe", ...LOOP), chosen("go.com", ...LOOP)])).toBe(false);
  expect([it.pc, it.question?.programs]).toEqual([null, ["GO.COM", "SETUP.EXE"]]);
  expect(await it.choose("GO.COM")).toBe(true);
  expect([it.pc?.name, it.question]).toEqual(["GO.COM", null]);
});

test("says why files can't run, and what runs goes on", async () => {
  const { desk: it, machine } = desk();
  await it.openFiles([chosen("game/readme.txt", 1), chosen("game/b.txt", 1)]);
  expect(it.problem).toBe("There is no DOS program in these files. Choose a .COM or .EXE file, with any files it needs.");
  const windows = new Uint8Array(256);
  windows.set([0x4d, 0x5a]);
  windows[0x18] = windows[0x3c] = 0x40;
  windows.set([0x50, 0x45], 0x40);
  await it.openFiles([chosen("word.exe", ...windows)]);
  expect(it.problem).toBe("WORD.EXE can't run here: this program needs Windows, and this is a PC with DOS.");
  windows.set([0x4c, 0x45], 0x40);
  await it.openFiles([chosen("war.exe", ...windows)]);
  expect(it.problem).toBe("WAR.EXE can't run here: this program needs a 32-bit PC, and only 16-bit ones run here so far.");
  expect([it.pc, machine.running]).toEqual([null, true]);
});

test("a program that turns out to be 32-bit runs on", async () => {
  const { desk: it } = desk();
  // MOV EAX,CR0; OR AL,1; MOV CR0,EAX: switch to protected mode
  await it.openFiles([chosen("late.com", 0x0f, 0x20, 0xc0, 0x0c, 0x01, 0x0f, 0x22, 0xc0, 0xf4)]);
  it.pc!.step("instruction", 3);
  expect([it.pc!.ending, it.pc!.computer.currentInstruction()]).toEqual(["", 0x7420 + 0x108]);
});

test("a program whose name DOS can't have is the reason there is none", async () => {
  const { desk: it } = desk();
  await it.openFiles([chosen("My Great Game.exe", ...LOOP)]);
  expect(it.problem).toContain("Left out: My Great Game.exe");
});

test("says that the PC couldn't be fetched, and can try again", async () => {
  let works = false;
  const { desk: it } = desk(async () => {
    if (!works) throw new Error("offline");
    return api;
  });
  expect(await it.startListed(DOS_PROGRAMS[0])).toBe(false);
  expect(it.problem).toContain("couldn't be downloaded");
  works = true;
  expect(await it.startListed(DOS_PROGRAMS[0])).toBe(true);
  expect(it.problem).toBe("");
});

test("what was picked last is what starts", async () => {
  const { desk: it, machine } = desk();
  const first = it.startListed(DOS_PROGRAMS[0]);
  it.showMachine();
  expect(await first).toBe(false);
  expect([it.pc, it.opening, machine.running]).toEqual([null, "", true]);
  const second = it.startListed(DOS_PROGRAMS[0]);
  await it.open("#view=play&program=pellet-eater");
  expect([await second, it.pc, machine.program?.id]).toEqual([false, null, "pellet-eater"]);
});

/** Makes a file called NEW, and then does nothing for ever. */
const MAKER = [0xb4, 0x3c, 0x31, 0xc9, 0xba, 0x0b, 0x01, 0xcd, 0x21, 0xeb, 0xfe, 0x4e, 0x45, 0x57, 0];
/** Let what was asked for get as far as it can by itself. */
const settle = () => new Promise((done) => setTimeout(done, 20));

test("asks before files that a program made are lost", async () => {
  const { desk: it } = desk();
  await it.startListed(DOS_PROGRAMS[0]);
  expect(await it.mayLeave()).toBe(true);
  await it.openFiles([chosen("make.com", ...MAKER)]);
  it.pc!.step("instruction", 10);
  it.pc!.resume();
  const { pc } = it;
  const stays = it.mayLeave();
  // It can't save anything more while someone decides.
  expect([it.losing?.files, pc!.running]).toEqual([["NEW"], false]);
  it.losing!.answer(false);
  expect([await stays, it.losing, pc!.running]).toEqual([false, null, true]);
  const leaves = it.mayLeave();
  it.losing!.answer(true);
  expect(await leaves).toBe(true);
});

test("asks about what was saved while someone chose among several programs", async () => {
  const { desk: it } = desk();
  await it.openFiles([chosen("make.com", ...MAKER)]);
  const { pc } = it;
  expect(await it.openFiles([chosen("a.com", ...LOOP), chosen("b.com", ...LOOP)])).toBe(false);
  expect(it.losing).toBe(null);
  pc!.step("instruction", 10);
  const first = it.choose("A.COM");
  await settle();
  expect([it.pc, it.losing?.files]).toEqual([pc, ["NEW"]]);
  it.losing!.answer(false);
  expect([await first, it.pc, it.question?.programs]).toEqual([false, pc, ["A.COM", "B.COM"]]);
  const second = it.choose("A.COM");
  await settle();
  it.losing!.answer(true);
  expect([await second, it.pc?.name]).toEqual([true, "A.COM"]);
});

test("doesn't ask about losing files for a program that can't run", async () => {
  const { desk: it } = desk();
  await it.openFiles([chosen("make.com", ...MAKER)]);
  it.pc!.step("instruction", 10);
  expect(await it.openFiles([chosen("empty.exe")])).toBe(false);
  expect([it.losing, it.pc?.name, it.problem]).toEqual([null, "MAKE.COM", "EMPTY.EXE can't run here: the file is empty."]);
});

test("an address that only changes the view loses nothing, so it doesn't ask", async () => {
  const { desk: it } = desk();
  await it.openFiles([chosen("make.com", ...MAKER)]);
  it.pc!.step("instruction", 10);
  await it.open("#view=inside");
  expect([it.losing, it.pc?.name]).toEqual([null, "MAKE.COM"]);
  const left = it.open("#view=play&program=pellet-eater");
  it.losing!.answer(false);
  await left;
  expect(it.pc?.name).toBe("MAKE.COM");
});

test("a C64 program takes the place of a PC, which waits while that is read", async () => {
  const { desk: it, machine } = desk();
  await it.openFiles([chosen("go.com", ...LOOP)]);
  const { pc } = it;
  expect([await it.openFile(chosen("notes.txt", 1).file), it.pc, pc!.running]).toEqual([false, pc, true]);
  expect(it.problem).toContain("notes.txt isn't a C64 program");
  const { file } = chosen("a.prg", 0x01, 0x08, 0x60);
  const bytes = await file.arrayBuffer();
  let read = (_: ArrayBuffer) => {};
  file.arrayBuffer = () => new Promise((done) => (read = done));
  const opens = it.openFile(file);
  await settle();
  expect([it.pc, pc!.running]).toEqual([pc, false]);
  read(bytes);
  expect(await opens).toBe(true);
  expect([it.pc, machine.title, machine.running, it.problem]).toEqual([null, "a.prg", true, ""]);
});

test("files that DOS can't tell apart are refused, and named", async () => {
  const { desk: it } = desk();
  expect(await it.openFiles([chosen("one/play.com", ...LOOP), chosen("two/PLAY.COM", ...LOOP)])).toBe(false);
  expect([it.pc, it.question]).toEqual([null, null]);
  expect(it.problem).toBe("In DOS, one/play.com and two/PLAY.COM would have the same name, PLAY.COM. Choose only one of them.");
});

test("knows files for a PC by their names", () => {
  expect(Desk.isForPc([chosen("game.EXE")])).toBe(true);
  expect(Desk.isForPc([chosen("a.prg")])).toBe(false);
  expect(Desk.isForPc([chosen("folder/a.prg")])).toBe(true);
  expect(Desk.isForPc([chosen("a.nes"), chosen("b.txt")])).toBe(true);
});
