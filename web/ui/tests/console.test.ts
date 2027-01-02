import { readFileSync } from "node:fs";
import type { Value } from "@benjamin-small/browser-terminal";
import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { describeStop } from "../src/lib/breakpoints";
import { commands, complete, greeting, register } from "../src/lib/console";
import { hex4 } from "../src/lib/hex";
import { Machine } from "../src/lib/machine.svelte";
import { bundled } from "./bundled";
import { spritesOn, stopAt } from "./sprites";

type Row = Record<string, string | number>;
let machine: Machine;
let now: number;
let said: string[];

beforeEach(() => {
  now = 0;
  machine = new Machine(() => 0);
  machine.start(bundled("pellet-eater"));
  machine.refresh(now);
  said = [];
});

/** Type a command and return its result. */
async function type(line: string, aborted = false): Promise<Value> {
  // The console keeps quoted words together.
  const [name, ...words] = (line.match(/'[^']*'|\S+/g) ?? []).map((word) => word.replaceAll("'", ""));
  const command = commands(machine).find((command) => command.name === name)!;
  return command.run(words, { say: (line) => said.push(line), signal: { aborted } });
}
const rows = async (line: string) => (await type(line)) as Row[];
const row = async (line: string) => (await type(line)) as Row;

/** Let the page run until the C64 pauses. */
function untilPaused(seconds: number) {
  for (let i = 0; i < seconds * 60 && machine.running; i++) machine.refresh((now += 1000 / 60));
}
const address = (name: string) => machine.names.find(name)!;

test("has the commands agreed on", () => {
  expect(commands(machine).map(({ name }) => name)).toEqual([
    "step", "tick", "frame", "over", "out", "until", "back", "continue", "pause", "speed", "jump", "reset",
    "regs", "next", "explain", "mem", "dis", "source", "uses", "blocks", "stack", "calls", "hot", "names", "name", "note",
    "banks", "switches", "voices", "writes", "line", "sprites",
    "set", "poke", "break", "watch", "off", "on", "delete",
  ]);
});

test("frame finishes pictures, unless something stops it first", async () => {
  const PICTURE = 63 * 312;
  await type("frame");
  const { vic, cpu } = machine.c64;
  expect([machine.running, vic.line, vic.cycle]).toEqual([false, 311, 63]);
  await type("frame 5");
  expect(machine.computer.cpu.cycles - cpu.cycles).toBe(5 * PICTURE);
  await type("break wait_for_frame");
  await type("frame 5");
  expect(machine.computer.cpu.cycles - cpu.cycles).toBeLessThan(7 * PICTURE);
  expect(machine.stop).toMatchObject({ reason: "breakpoint" });
});

test("speed slows the machine down, and back to real", async () => {
  await type("speed 20000");
  expect([machine.speed, machine.running]).toEqual([20000, true]);
  await type("speed");
  expect(said.at(-1)).toBe("It runs at 20,000 cycles a second.");
  await type("speed real");
  expect(machine.speed).toBe(machine.realTime);
  await type("speed 99999999");
  expect(machine.speed).toBe(machine.realTime);
  expect(said.at(-1)).toBe("It runs as fast as a real one.");
  await expect(type("speed 0")).rejects.toThrow("'0' is not a speed. Use cycles a second, such as 20000, or real.");
  await expect(type("speed fast")).rejects.toThrow("'fast' is not a speed.");
});

/** What was explained, as words, because the command line tool cuts it into lines. */
const words = (lines: string[]) => lines.join(" ").trim().split(/\s+/);

test("answers as `emu6502 debug` does", async () => {
  await machine.openFile(new File([readFileSync("../../examples/fibonacci.prg")], "fibonacci.prg"));
  machine.pause();
  const session = readFileSync("../../crates/cli/tests/debug-session.txt", "utf8").replaceAll("\r", "");
  for (const part of session.split(/^> /m).slice(1)) {
    const [command, ...reply] = part.trimEnd().split("\n");
    let result: Value;
    said.length = 0;
    try {
      result = await type(command);
    } catch (error) {
      expect((error as Error).message.replace(/\.$/, ""), command).toBe(reply[0].replace(/\.$/, ""));
      continue;
    }
    if (command === "continue") {
      untilPaused(1);
      expect(describeStop(machine, machine.stop!)).toContain("Paused at");
      result = await type("regs");
      reply.shift(); // "Breakpoint."
    }
    if (reply[0].startsWith("Went back")) expect(said.at(-1), command).toBe(reply.shift());
    if (command.startsWith("explain")) {
      expect(words(said.splice(0)), command).toEqual(words(reply));
      continue;
    }
    if (command === "next") {
      const parts = (result as Row[]).map(({ what, does }) => `${String(what).padEnd(4)}  ${does}`);
      expect([...said.splice(0), ...parts], command).toEqual(reply);
      continue;
    }
    if (/^(name|note) /.test(command)) {
      expect(said, command).toEqual(reply);
      continue;
    }
    if (!Array.isArray(result)) {
      const { a, x, y, sp, flags, next } = result as Row;
      expect(`A=${a} X=${x} Y=${y} SP=${sp} ${flags}`, command).toBe(reply[0]);
      expect(reply[1], command).toContain(next);
    } else if (command === "stack") {
      const bytes = reply.map((line) => line.slice(6, 53).trim()).join(" ");
      expect((result as Row[]).map(({ value }) => value).join(" "), command).toBe(bytes);
    } else if (command === "calls" && result.length > 0) {
      const calls = (result as Row[]).map(({ at, code }) => [String(at).slice(0, 4), code]);
      expect(reply.map((line) => [line.slice(0, 4), line.slice(16)]), command).toEqual(calls);
    } else if (command === "break" && result.length > 0) {
      const [{ address, now }] = result as Row[];
      expect(reply[0], command).toMatch(new RegExp(`^${address}.*${now}$`));
    } else if (result.length > 0) {
      const lines = (result as Row[]).map(asLine);
      // `tick` there also shows the registers.
      const expected = command.startsWith("tick") ? reply.slice(0, -1).map((line) => line.slice(10)) : reply;
      expect(lines, command).toEqual(expected);
      if (command.startsWith("tick")) {
        // The C64 on the page has been running for longer.
        const [first] = result as Row[];
        const cycles = reply.slice(0, -1).map((line) => Number(line.slice(0, 8)) - Number(reply[0].slice(0, 8)));
        expect((result as Row[]).map(({ cycle }) => Number(cycle) - Number(first.cycle))).toEqual(cycles);
      }
    } else {
      const [found] = reply[0].match(/(?<=\$)[0-9A-F]{4}/) ?? ["Nothing"];
      expect(said.at(-1), command).toContain(found);
    }
  }
});

test("answers about sound as `emu6502 debug` does", async () => {
  const cartridge = readFileSync("../../examples/note.nes");
  await machine.openFile(new File([cartridge], "note.nes"));
  machine.pause();
  // It has just been switched on. The tool gets it to its first instruction before asking.
  await type("step");
  const session = readFileSync("../../crates/cli/tests/debug-session-nes.txt", "utf8").replaceAll("\r", "");
  for (const part of session.split(/^> /m).slice(1)) {
    const [command, ...reply] = part.trimEnd().split("\n");
    said = [];
    const result = await type(command);
    if (command.startsWith("explain")) expect(words(said), command).toEqual(words(reply));
    if (command === "continue") untilPaused(1);
    if (command.startsWith("frame")) {
      const { a, x, y, sp, flags, next } = result as Row;
      expect(`A=${a} X=${x} Y=${y} SP=${sp} ${flags}`, command).toBe(reply[0]);
      const isPartway = reply[1].startsWith("In the middle");
      if (isPartway) expect(next, command).toBe(`partway through ${reply[1].match(/of (\w+)\./)![1]}`);
      else expect(reply[1], command).toContain(next);
    }
    if (command !== "voices") continue;
    const voices = reply.slice(0, 5);
    const writes = reply.slice(6);
    for (const [index, { voice, note, pitch, volume, doing }] of (result as Row[]).entries()) {
      const line = voices[index];
      expect(line, command).toContain(String(voice));
      expect(String(doing).startsWith("Silent") || doing === "No recording is playing.", line).toBe(line.includes("silent"));
      if (line.includes("silent")) continue;
      expect(line.slice(11).split(/\s+/).join(" "), line).toBe(`${note ? `${note} ${pitch}` : "no note"} volume ${volume}`);
    }
    const listed = ((await type("writes")) as Row[]).slice(0, writes.length).reverse();
    expect(listed.map(({ cycle, address, value, by }) => `${cycle}  ${address} = ${value}, by ${by}`)).toEqual(
      writes.map((line) => line.trim()),
    );
  }
});

test("answers about a C64's sound as `emu6502 debug` does", async () => {
  const program = readFileSync("../../examples/note-c64.prg");
  await machine.openFile(new File([program], "note-c64.prg"));
  machine.pause();
  const session = readFileSync("../../crates/cli/tests/debug-session-c64-sound.txt", "utf8").replaceAll("\r", "");
  for (const part of session.split(/^> /m).slice(1)) {
    const [command, ...reply] = part.trimEnd().split("\n");
    said = [];
    const result = await type(command);
    if (command.startsWith("explain")) expect(words(said), command).toEqual(words(reply));
    if (command === "continue") untilPaused(1);
    if (command !== "voices") continue;
    const line = (name: string) => reply.find((it) => it.startsWith(name))!.slice(11);
    for (const { voice, note, pitch, level, doing } of result as Row[]) {
      const expected = line(String(voice));
      expect(String(doing).startsWith("Silent."), expected).toBe(expected.startsWith("silent"));
      if (expected.startsWith("silent")) continue;
      const [, plays, loud, stage] = expected.match(/^(.*?) +level (\d+) of 255, (\w+)/)!;
      expect(plays.split(/\s+/).join(" ")).toBe(note ? `${note} ${pitch}` : "no note");
      // The chip's timers never stop, so where they are when a program starts isn't always the same.
      expect(Math.abs(Number(loud) - Number(level)), expected).toBeLessThanOrEqual(2);
      expect(doing).toMatch({ rising: /Rising/, falling: /Falling/, holding: /Held/, fading: /Fading/ }[stage]!);
      expect(String(doing).includes("Filtered"), expected).toBe(expected.endsWith("filtered"));
    }
    const filter = said.at(-1);
    expect(filter).toMatch(line("Filter").startsWith("no voice") ? /No voice goes through it/ : /below 6,012 Hz .*strength 0 of 15/);
    expect(filter).toContain(`Volume ${line("Volume")}.`);
    const writes = reply.slice(6).map((it) => it.trim().split(/ +/).slice(1).join(" "));
    const listed = ((await type("writes")) as Row[]).slice(0, writes.length).reverse();
    expect(listed.map(({ address, value, by }) => `${address} = ${value}, by ${by}`)).toEqual(writes);
  }
});

test("the console's writes say what they told the chip", async () => {
  machine.start(bundled("night-train"));
  const { nes } = machine;
  nes!.busWrite(0x4015, 1);
  const [latest, ...others] = await rows("writes");
  expect(latest).toMatchObject({ address: "4015", value: "01", told: "Switch on Pulse 1, and the rest off", by: "hand" });
  expect(others.map(({ by }) => by)).toContain("start_note");
  machine.start(bundled("pellet-eater"));
  machine.c64.busWrite(0xd418, 15);
  expect((await rows("writes"))[0]).toMatchObject({ address: "D418", value: "0F", told: "Volume 15 of 15", by: "hand" });
});

/** A row of a table, laid out as the command line tool would. */
function asLine(row: Row): string {
  const star = (code: string) => (code.startsWith("*") ? code : ` ${code}`);
  if ("purpose" in row) return `${row.address} = ${row.value}  ${String(row.does).padEnd(5)}  ${row.purpose}`;
  if ("does" in row) return `${String(row.does).padEnd(8)}  ${asLine({ address: row.address, bytes: row.bytes, code: row.code })}`;
  if ("code" in row) return `${row.address}  ${String(row.bytes).padEnd(8)} ${star(String(row.code))}`;
  return `${row.address}  ${String(row.bytes).padEnd(47)}  ${row.text}`;
}

test("names and comments show in what the other commands say", async () => {
  expect((await rows("name")).length).toBe(0);
  expect(said.at(-1)).toContain("You haven't named anything yet");
  const move = machine.names.find("bank_pellets")!;
  const at = move.toString(16).toUpperCase().padStart(4, "0");
  await type("name bank_pellets sneak");
  expect(said.at(-1)).toBe(`${at} is now called sneak.`);
  await type("note sneak 'goes left,' then right");
  const [line] = await rows("dis sneak 1");
  expect([line.label, line.comment]).toEqual(["sneak", "goes left, then right"]);
  expect(await rows("name")).toEqual([{ address: at, name: "sneak", comment: "goes left, then right" }]);
  expect((await rows("names sneak")).length).toBe(1);
  await type("name sneak");
  expect(said.at(-1)).toBe(`${at} is no longer called sneak. It is bank_pellets again.`);
  await expect(type("name bank_pellets")).rejects.toThrow("is the program's own name");
  await expect(type("name 0049 bank_pellets")).rejects.toThrow(`'bank_pellets' is already the name of ${at}.`);
  await expect(type("name 0200-02ff buffer")).rejects.toThrow("That is about one address.");
});

test("takes a name wherever an address goes", async () => {
  await type("poke lives 9");
  expect(await rows("mem lives 1")).toEqual([{ address: "000A", bytes: "09", text: "." }]);
  expect((await rows("dis bank_pellets 1"))[0]).toMatchObject({ label: "bank_pellets", code: "LDX cheeks" });
  expect(await row("jump BANK_PELLETS")).toMatchObject({ pc: "09C1", next: "LDX cheeks", where: "bank_pellets" });
});

test("source shows the line that made something, among those around it", async () => {
  const lines = await rows("source bank_pellets 6");
  expect(said).toEqual(["roms/pellet-eater/rules.s"]);
  expect(lines).toHaveLength(6);
  const at = lines.findIndex(({ here }) => here === ">");
  expect(String(lines[at].source).trim()).toBe("ldx cheeks");
  expect(lines[at - 1].source).toBe("bank_pellets:");
  await type("poke bank_pellets ea");
  await type("source bank_pellets");
  expect(said.at(-1)).toMatch(/^Memory has changed since\. This line made A6 at 09C1, and now it is EA\.$/);
  await expect(type("source e544")).rejects.toThrow("None of its source is at E544");
  machine.startAtPrompt();
  await expect(type("source")).rejects.toThrow("There is only source for the page's own programs.");
});

test("uses takes a name, and says when there are none", async () => {
  const found = await rows("uses cheeks");
  expect(found.map(({ does }) => does)).toContain("changes");
  expect(found.find(({ does }) => does === "changes")).toMatchObject({ code: "INC cheeks", label: expect.stringMatching(/^arrive\+/) });
  expect((await rows("uses bank_pellets")).every(({ does }) => does === "calls" || does === "jumps")).toBe(true);
  expect(await rows("uses c123")).toEqual([]);
  expect(said.at(-1)).toBe("Nothing that was found names C123. To catch a use through a pointer: break c123 read");
  machine.start(bundled("deep-roots"));
  const hidden = [0, 1, 2, 3].find((bank) => bank !== machine.nes!.bankAt(0x8000));
  await expect(type(`uses ${hidden}:8000`)).rejects.toThrow("isn't in view");
});

test("blocks shows how a routine branches, by name", async () => {
  machine.start(bundled("turnip-patrol"));
  const found = await rows("blocks move_raider");
  expect(found[0]).toMatchObject({ block: 1, label: "move_raider", code: "LDY raider_state,X", then: "" });
  expect(found[1]).toMatchObject({ block: 1, code: "BNE $10FC", then: "move_raider+9 if it jumps, or else move_raider+4" });
  expect(found.filter(({ then }) => String(then).includes("leaves")).map(({ then }) => then)).toEqual([
    "leaves for dive if it jumps, or else move_raider+E",
    "leaves for pull if it jumps, or else move_raider+11",
    "leaves for climb if it jumps, or else move_raider+14",
  ]);
  // From anywhere inside it, the same. And without an address, the routine that is running.
  expect(await rows(`blocks ${(address("move_raider") + 9).toString(16)}`)).toEqual(found);
  expect((await rows("blocks")).length).toBeGreaterThan(0);
});

test("blocks says when a branch goes the only way that is code", async () => {
  machine.start(bundled("deep-roots"));
  // The branch at its end is always taken, as a table comes after it.
  const found = await rows("blocks fill_room");
  expect(found.filter(({ then }) => then !== "").at(-1)!.then).toMatch(/^fill_room\+\S+ if it jumps$/);
});

test("blocks by itself is about the routine that runs, whichever bank someone looks at", async () => {
  machine.start(bundled("deep-roots"));
  machine.refresh(now);
  for (let i = 0; i < 120; i++) machine.refresh((now += 1000 / 60));
  machine.pause();
  const nes = machine.nes!;
  nes.jumpTo(0x8000);
  const own = nes.peek(0x8000);
  const before = await rows("blocks");
  expect([0, 1, 2, 3, 4, 5, 6].some((bank) => {
    machine.lookAtBank(bank);
    return nes.peek(0x8000) !== own;
  })).toBe(true);
  const kinds = nes.findCode();
  expect(await rows("blocks")).toEqual(before);
  // It leaves what the page shows as it was.
  expect(nes.findCode()).toEqual(kinds);
});

test("changing something leaves the game running", async () => {
  for (const line of ["poke lives 9", "set d 0", "set y 5", "break bank_pellets", "watch lives", "regs", "hot"]) {
    await type(line);
    expect(machine.running, line).toBe(true);
  }
});

test("stepping, ticking and pausing leave it paused", async () => {
  for (const line of ["step", "tick", "pause"]) {
    machine.resume();
    await type(line);
    expect(machine.running, line).toBe(false);
  }
});

test("ticks carry on counting, and only redraw the page once", async () => {
  machine.pause();
  let draws = 0;
  machine.onPaint(() => draws++);
  draws = 0;
  const first = await rows("tick 600");
  expect(draws).toBeLessThan(10);
  const second = await rows("tick 2");
  const cycles = [...first, ...second].map(({ cycle }) => cycle as number);
  expect(cycles).toEqual(Array.from({ length: 602 }, (_, index) => cycles[0] + index));
  expect(machine.c64.cpu.cycles).toBe(cycles[601] + 1);
});

test("a long run of steps can be interrupted", async () => {
  const before = machine.c64.cpu.cycles;
  await type("step 100000000", true);
  expect(machine.c64.cpu.cycles).toBe(before);
  await type("step 12000");
  expect(machine.c64.cpu.cycles - before).toBeGreaterThan(24_000);
});

test("stops at a routine, and says so", async () => {
  await type("break bank_pellets");
  untilPaused(20);
  expect(machine.running).toBe(false);
  expect(describeStop(machine, machine.stop!)).toBe("Paused at 09C1 (bank_pellets): LDX cheeks");
});

test("says what changed a watched byte", async () => {
  await type("watch cheeks");
  untilPaused(20);
  expect(describeStop(machine, machine.stop!)).toMatch(
    /^Paused: 000F \(cheeks\) changed from 00 to 01 by \w+ cheeks, at [0-9A-F]{4} \(in \w+\)\.$/,
  );
  await type("delete cheeks");
  await type("watch d012");
  machine.resume();
  untilPaused(1);
  expect(describeStop(machine, machine.stop!)).toMatch(/^Paused: D012 .* by itself, not by an instruction\.$/);
});

test("lists what will pause it, and forgets it again", async () => {
  await type("break");
  expect(said.at(-1)).toBe("Nothing will pause it.");
  await type("break bank_pellets");
  await type("break bank_pellets");
  await type("watch lives");
  expect(await rows("break")).toEqual([
    { pauses: "at", address: "09C1", name: "bank_pellets", now: "LDX cheeks", only_if: "", times: 0, on: "yes" },
    { pauses: "when it changes", address: "000A", name: "lives", now: "03", only_if: "", times: 0, on: "yes" },
  ]);
  await type("delete lives");
  await type("delete bank_pellets");
  expect(await rows("break")).toEqual([]);
  await expect(type("delete lives")).rejects.toThrow("Nothing pauses at 000A (lives)");
});

test("pauses for a condition, with names in it", async () => {
  await type("break lives written if 'lives < 3'");
  expect(said.at(-1)).toBe("Will pause when 000A (lives) is written, if lives < 03.");
  const code = address("bank_pellets");
  for (const lives of [4, 1]) {
    // At the start of a routine, put in STA lives.
    [0xa9, lives, 0x85, address("lives")].forEach((byte, index) => machine.c64.poke(code + index, byte));
    await type("jump bank_pellets");
    await type("step 2");
    expect(machine.stop !== null, `${lives} lives`).toBe(lives < 3);
  }
  expect(describeStop(machine, machine.stop!)).toBe(
    "Paused: 000A (lives) was written with 01 by STA lives, at 09C3 (in bank_pellets).",
  );
  expect(await rows("break")).toMatchObject([{ pauses: "when it is written", only_if: "lives < 03", times: 1 }]);
});

test("a breakpoint can be off for a while, or for several addresses", async () => {
  await type("break bank_pellets");
  await type("off bank_pellets");
  expect(await rows("break")).toMatchObject([{ on: "no" }]);
  untilPaused(3);
  expect(machine.running).toBe(true);
  await type("on bank_pellets");
  untilPaused(20);
  expect(machine.running).toBe(false);
  await type("watch 0400-07e7");
  expect(said.at(-1)).toBe("Will pause when 0400-07E7 changes.");
  await type("delete 0400-07e7");
  expect(await rows("break")).toHaveLength(1);
});

test("says what is wrong with a breakpoint, and adds nothing", async () => {
  for (const [line, problem] of [
    ["break lives sometimes", "'sometimes' should be read, written, changed or if"],
    ["watch lives changed", "'changed' should be if"],
    ["break lives if", "What should it check?"],
    ["break lives if 'pizza = 1'", "'pizza' is not a register, a flag"],
    ["break 0400-0300", "ends before it starts"],
    ["off lives", "Nothing pauses at 000A (lives)"],
  ]) await expect(type(line), line).rejects.toThrow(problem);
  expect(machine.breakpoints).toEqual([]);
});

test("steps over, out and to a place, and says who called", async () => {
  await type("until draw_column");
  untilPaused(20);
  expect(machine.c64.nextInstruction()).toBe(address("draw_column"));
  const [caller] = await rows("calls");
  expect(caller).toMatchObject({ code: "JSR draw_column", then: "called", to: `${hex4(address("draw_column"))} (draw_column)` });
  const back = parseInt(String(caller.at), 16);
  await type("out");
  expect(machine.c64.nextInstruction()).toBe(back + 3);
  await type(`jump ${back.toString(16)}`);
  expect(await row("over")).toMatchObject({ pc: hex4(back + 3) });
});

test("a step that takes long says what it waits for", async () => {
  machine.pause();
  expect(await type("until 9999")).toEqual([]);
  expect(said.at(-1)).toMatch(/^Running to 9999 .*Type pause to give up\.$/);
  await type("pause");
  expect(machine.goal).toBeNull();
});

test("lists the busiest routines, busiest first", async () => {
  for (let i = 0; i < 60; i++) machine.refresh((now += 1000 / 60));
  const busiest = await rows("hot");
  const percents = busiest.map(({ percent }) => percent as number);
  expect(percents).toEqual([...percents].sort((one, other) => other - one));
  expect(percents.reduce((sum, percent) => sum + percent)).toBeCloseTo(100, 0);
});

test("finds names by part of them", async () => {
  expect(await rows("names bank")).toEqual([
    { name: "unbanked", address: "000E", kind: "variable" },
    { name: "bank_pellets", address: "09C1", kind: "program" },
  ]);
  machine.startAtPrompt();
  expect(await rows("names")).toEqual([]);
  expect(said.at(-1)).toContain("This program came without names");
});

test("explains a change that can't be seen, and mistakes", async () => {
  machine.startAtPrompt();
  await type("poke e000 1 2");
  expect(said.at(-1)).toContain("which can't change");
  machine.start(bundled("pellet-eater"));
  const before = machine.c64.peek(address("lives"));
  for (const [line, problem] of [
    ["mem pizza", "'pizza' is not a name or a hexadecimal address"],
    ["mem 10000", "'10000' is not"],
    ["poke lives 4 zz", "'zz' is not a hexadecimal byte"],
    ["poke ffff 1 2", "past the end of memory"],
    ["step lots", "'lots' is not a count"],
    ["dis lives 5000", "5000 is too many to list"],
    ["set irq 2", "irq can only be 0 or 1"],
  ]) await expect(type(line), line).rejects.toThrow(problem);
  expect(machine.c64.peek(address("lives"))).toBe(before);
});

test("a locked up processor needs jump or reset", async () => {
  await machine.openFile(new File([new Uint8Array([0x00, 0xc0, 0x02])], "jam.prg"));
  machine.refresh(now);
  untilPaused(1);
  expect(describeStop(machine, machine.stop!)).toContain("locked up at C000");
  await expect(type("continue")).rejects.toThrow("locked up");
  await type("reset");
  await type("continue");
  expect(machine.running).toBe(true);
});

test("short names do the same", () => {
  const names: string[] = [];
  register({ registerCommand: ({ name }) => names.push(name) }, machine);
  expect(names.filter((name) => name.length === 1).sort()).toEqual(["b", "c", "d", "j", "m", "n", "o", "r", "s", "t", "u"]);
  expect(names).toHaveLength(39 + 11);
});

test("Tab offers what fits", () => {
  expect(complete(machine, "break", 0)).toContain("bank_pellets");
  expect(complete(machine, "b", 0)).toContain("bank_pellets");
  expect(complete(machine, "set", 0)).toContain("pc");
  expect(complete(machine, "mem", 1)).toEqual([]);
  expect(complete(machine, "hot", 0)).toEqual([]);
});

test("the greeting only suggests what works here", async () => {
  expect(greeting(machine)).toContain("poke lives 9");
  for (const program of programs()) {
    machine.start(program);
    expect(program.suggestions.length).toBeGreaterThan(0);
    for (const suggestion of program.suggestions) {
      expect(greeting(machine)).toContain(suggestion);
      await type(suggestion); // It throws if it doesn't work
    }
  }
  machine.startAtPrompt();
  expect(greeting(machine)).toContain("mem d020");
  for (const { suggestions } of programs()) {
    for (const suggestion of suggestions) expect(greeting(machine)).not.toContain(suggestion);
  }
});

test("a count ends at the first breakpoint, however much of it is left", async () => {
  await machine.openFile(new File([readFileSync("../../examples/fibonacci.prg")], "fibonacci.prg"));
  machine.pause();
  await type("break 0616");
  for (const [times, line] of ["step 20000", "tick 1000"].entries()) {
    await type(line);
    expect(machine.stop, line).toMatchObject({ reason: "breakpoint" });
    expect(machine.c64.cpu.pc, line).toBe(0x0616);
    expect(machine.breakpoints[0].hits, line).toBe(times + 1);
  }
});

test("shows what the C64's video chip does on a line", async () => {
  spritesOn(machine);
  stopAt(machine, 101, 60);
  const line = await rows("line");
  expect(said.at(-1)).toBe("Line 101, cycle 60 of 63. Cycles after 60 are from the line before.");
  // The chip looks up where a sprite's shape is on every other cycle.
  expect(line.map(({ cycles }) => cycles)).toEqual([
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11-15", "16-54", "55", "56-57", "58-59", "60", "61", "62", "63",
  ]);
  const on = (cycles: string) => line.find((row) => row.cycles === cycles);
  expect(on("16-54")).toEqual({ cycles: "16-54", first_half: "dots", second_half: "", processor: "runs" });
  expect(on("58-59")).toEqual({ cycles: "58-59", first_half: "sprite 0", second_half: "sprite 0", processor: "waits" });
});

test("lists the sprites in the C64's picture", async () => {
  spritesOn(machine);
  expect(await rows("sprites")).toEqual([
    { sprite: 0, x: 100, y: 100, size: "24 by 21", colors: "Yellow", order: "in front", touched: "the picture", shape: "0340" },
  ]);
  machine.c64.busWrite(0xd015, 0);
  for (let frame = 0; frame < 2; frame++) machine.c64.runFrame();
  expect(await rows("sprites")).toEqual([]);
  expect(said.at(-1)).toBe("There are no sprites in the picture.");
});

test("the video chip's commands are for a C64", async () => {
  machine.start(bundled("night-train"));
  for (const command of ["line", "sprites"]) await expect(type(command)).rejects.toThrow("An NES is running. This is about the C64's video chip.");
});

test("explain by itself is about the instruction that runs next, whichever bank someone looks at", async () => {
  machine.start(bundled("deep-roots"));
  machine.refresh(now);
  for (let i = 0; i < 120; i++) machine.refresh((now += 1000 / 60));
  machine.pause();
  const nes = machine.nes!;
  nes.jumpTo(0x8000);
  const own = nes.peek(0x8000);
  await type("explain");
  const before = said;
  const differs = (bank: number) => {
    machine.lookAtBank(bank);
    return nes.peek(0x8000) !== own;
  };
  expect([0, 1, 2, 3, 4, 5, 6].some(differs)).toBe(true);
  said = [];
  await type("explain");
  expect(said).toEqual(before);
});
