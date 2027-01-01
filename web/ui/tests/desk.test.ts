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

test("a program that turns out to be 32-bit says so when it stops", async () => {
  const { desk: it } = desk();
  // MOV EAX,CR0; OR AL,1; MOV CR0,EAX: switch to protected mode
  await it.openFiles([chosen("late.com", 0x0f, 0x20, 0xc0, 0x0c, 0x01, 0x0f, 0x22, 0xc0, 0xf4)]);
  it.pc!.step("instruction", 3);
  expect(it.pc!.ending).toBe("LATE.COM is a 32-bit program, and only 16-bit ones run here so far.");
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
});

test("asks before files that a program made are lost", async () => {
  const { desk: it } = desk();
  await it.startListed(DOS_PROGRAMS[0]);
  let left = 0;
  it.leave(() => left++);
  expect([left, it.losing]).toEqual([1, null]);
  // A file that a program made, as it makes them.
  const maker = chosen("make.com", 0xb4, 0x3c, 0x31, 0xc9, 0xba, 0x0a, 0x01, 0xcd, 0x21, 0xf4, 0x4e, 0x45, 0x57, 0);
  await it.openFiles([maker]);
  it.pc!.step("instruction", 10);
  it.leave(() => left++);
  expect([left, it.losing?.files]).toEqual([1, ["NEW"]]);
});

test("knows files for a PC by their names", () => {
  expect(Desk.isForPc([chosen("game.EXE")])).toBe(true);
  expect(Desk.isForPc([chosen("a.prg")])).toBe(false);
  expect(Desk.isForPc([chosen("folder/a.prg")])).toBe(true);
  expect(Desk.isForPc([chosen("a.nes"), chosen("b.txt")])).toBe(true);
});
