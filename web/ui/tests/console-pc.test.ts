import type { Value } from "@benjamin-small/browser-terminal";
import * as api from "emu6502-wasm-pc";
import { beforeEach, expect, test } from "vitest";
import { commands, commandsOf, complete, greeting, register, suggestions } from "../src/lib/console";
import { Machine } from "../src/lib/machine.svelte";
import { PcMachine } from "../src/lib/pc.svelte";

type Row = Record<string, string | number>;
let machine: PcMachine;
let said: string[];

/** Opens a file that isn't there, again and again. It begins with a call. */
const PROGRAM = [
  0xe8, 0x02, 0x00, // 0100 CALL 0105
  0xeb, 0xfb, //       0103 JMP 0100
  0xb8, 0x00, 0x3d, // 0105 MOV AX,3D00
  0xba, 0x0e, 0x01, // 0108 MOV DX,010E
  0xcd, 0x21, 0xc3, // 010B INT 21, RET
  ...new TextEncoder().encode("LEVEL1.DAT\0"),
];

beforeEach(() => {
  const files = [{ name: "NOTES.TXT", bytes: new Uint8Array(12) }];
  machine = new PcMachine(api, { title: "Test", program: { name: "TEST.COM", bytes: Uint8Array.from(PROGRAM) }, files }, () => 0);
  machine.pause();
  said = [];
});

async function type(line: string): Promise<Value> {
  const [name, ...words] = (line.match(/'[^']*'|\S+/g) ?? []).map((word) => word.replaceAll("'", ""));
  const command = commandsOf(machine).find((command) => command.name === name || command.short === name)!;
  return command.run(words, { say: (line) => said.push(line), signal: { aborted: false } });
}
const rows = async (line: string) => (await type(line)) as Row[];
const row = async (line: string) => (await type(line)) as Row;

test("every command of the other computers is there, and works or says why not", async () => {
  const names = commandsOf(machine).map(({ name }) => name);
  expect(new Set(names).size).toBe(names.length);
  for (const { name, short } of commands(new Machine(() => 0))) {
    expect(names).toContain(name);
    if (short && names.indexOf(name) >= 0) expect(commandsOf(machine).find((it) => it.name === name)!.short, name).toBe(name === "tick" ? undefined : short);
  }
  await expect(type("voices")).rejects.toThrow("The PC here has no sound yet.");
  await expect(type("tick")).rejects.toThrow(/Type step/);
  await expect(type("sprites")).rejects.toThrow(/no sprites/);
});

test("lists memory from any way to write an address", async () => {
  // The screen's letters, each with its colors.
  machine.computer.poke(0xb8000, 0x41);
  const [first, ...more] = await rows("mem b800:0000 16");
  expect(more).toEqual([]);
  expect(first).toMatchObject({ address: "B800:0000", bytes: expect.stringMatching(/^41( [0-9A-F]{2}){15}$/), text: expect.stringMatching(/^A.{15}$/) });
  for (const at of ["0742:0100", "cs:0100", "$7520", "0100"]) expect((await rows(`mem ${at} 3`))[0].bytes, at).toBe("E8 02 00");
  await expect(type("mem here")).rejects.toThrow(/is not an address/);
});

test("steps, goes back, and says where it is", async () => {
  expect(await row("regs")).toMatchObject({ cs: "0742", ip: "0100", next: "CALL 0105", where: "0742:0100 (in Program)" });
  expect(await row("step 2")).toMatchObject({ eax: "00003D00", ip: "0108" });
  expect(await rows("calls")).toEqual([{ at: "0742:0100", then: "called 0742:0105" }]);
  expect((await rows("stack"))[0]).toMatchObject({ value: "0103", returns_to: "0742:0103" });
  expect(await row("out")).toMatchObject({ ip: "0103" });
  expect(await row("until 0108")).toMatchObject({ ip: "0108" });
  expect(await row("back 1")).toMatchObject({ ip: "0105" });
  expect(await row("jump 0742:0103")).toMatchObject({ ip: "0103", next: "JMP 0100" });
  expect((await rows("dis 0105 2")).map(({ address, code }) => `${address} ${code}`)).toEqual(["0742:0105 MOV AX,3D00", "0742:0108 MOV DX,010E"]);
});

test("says what comes next", async () => {
  await type("step 3");
  await type("next");
  expect(said).toEqual([expect.stringMatching(/^INT 21: asks DOS to open a file: LEVEL1.DAT, to read, .*\.$/)]);
});

test("changes registers, flags and memory", async () => {
  expect(await row("set ax 12")).toMatchObject({ eax: "00000012" });
  expect(await row("set ah 34")).toMatchObject({ eax: "00003412" });
  expect((await row("set cf 1")).flags).toMatch(/C$/);
  await expect(type("set ah 1234")).rejects.toThrow();
  await expect(type("set cf 2")).rejects.toThrow();
  await expect(type("set qx 1")).rejects.toThrow("There is no register or flag called 'qx'.");
  expect((await rows("poke ds:0200 1 2 ff"))[0].bytes).toBe("01 02 FF");
  await expect(type("poke ds:0200 3 zz")).rejects.toThrow(/not a hexadecimal byte/);
  expect(machine.computer.peek(0x7620)).toBe(1);
});

test("pauses for places, bytes and requests", async () => {
  await type("break 0108 if 'ax = 3d00'");
  await type("watch ds:0200-020f");
  await type("break dos 3d");
  await type("break ds:0080 read");
  expect(said).toEqual([
    "Will pause for 0742:0108: before it runs, if AX = 3D00.",
    expect.stringMatching(/^Will pause for 0742:0200-020F: when it changes\.$/),
    "Will pause for DOS 3D (open a file): before it asks.",
    expect.stringMatching(/^Will pause for .*0080: when it is read\.$/),
  ]);
  await type("off dos 3d");
  await type("delete ds:0080");
  expect((await rows("break")).map(({ for: name, on }) => `${name} ${on}`)).toEqual([
    "0742:0108 yes", expect.stringMatching(/0200-020F yes$/), "DOS 3D (open a file) no",
  ]);
  await type("on dos 3d");
  await type("delete 0108");
  machine.resume();
  machine.refresh(0);
  machine.refresh(20);
  expect(machine.panels.stopped()).toMatch(/before it asks DOS to open a file/);
  await expect(type("delete 0108")).rejects.toThrow(/Nothing pauses for 0108/);
  await expect(type("watch dos 3d")).rejects.toThrow(/Only an address/);
  await expect(type("break 0100 iff")).rejects.toThrow();
  await expect(type("break 0100 if")).rejects.toThrow(/What should it check/);
});

test("lists what was asked, the files and the areas", async () => {
  await type("step 5");
  expect((await rows("requests"))[0]).toMatchObject({ at: "0742:010B", asked: "DOS to open a file: LEVEL1.DAT, to read" });
  expect((await rows("files")).map(({ name, bytes }) => `${name} ${bytes}`)).toEqual([`TEST.COM ${PROGRAM.length}`, "NOTES.TXT 12"]);
  expect((await rows("areas")).find(({ here }) => here)).toMatchObject({ is: "Program" });
});

test("types for the program", async () => {
  // Read a line of letters with INT 21, 0A.
  const reader = [0xb4, 0x01, 0xcd, 0x21, 0xeb, 0xfa];
  machine = new PcMachine(api, { title: "Test", program: { name: "R.COM", bytes: Uint8Array.from(reader) }, files: [] }, () => 0);
  await type("type hi there");
  machine.refresh(0);
  for (let now = 20; now < 400; now += 20) machine.refresh(now);
  expect(machine.computer.text()!.join("\n")).toContain("hi there");
});

test("explains the debugger, and not a 6502", async () => {
  await type("explain breakpoint");
  expect(said.join(" ")).toMatch(/pause/i);
  await expect(type("explain lda")).rejects.toThrow(/Only the debugger itself/);
});

test("greets, suggests what works, and gives its commands back", async () => {
  expect(greeting(machine)).toContain("This is the PC on the page.");
  for (const example of suggestions(machine).replace("Try: ", "").split(/ {2,}/)) await type(example);
  expect(complete(machine, "set", 0)).toContain("eax");
  expect(complete(machine, "mem", 0)).toEqual([]);
  const names = register({ registerCommand: () => {} }, machine);
  expect(names).toContain("requests");
  expect(names).toContain("m");
});

test("lists code in the segment that was asked for, from the first line to the last", async () => {
  // At 0752:0000 and so at 0742:0100: CALL 0105, JMP 0100
  expect((await rows("dis 0752:0000 2")).map(({ address, code }) => `${address} ${code}`)).toEqual(["0752:0000 CALL 0005", "0752:0003 JMP 0000"]);
});

test("only the page's menu chooses a PC's speed, as its chips have to know it too", async () => {
  const before = [machine.speed, machine.computer.cyclesPerSecond];
  await expect(type("speed 1000000")).rejects.toThrow("Speed");
  expect([machine.speed, machine.computer.cyclesPerSecond]).toEqual(before);
});
