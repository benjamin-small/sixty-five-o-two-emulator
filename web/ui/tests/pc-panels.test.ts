import * as api from "emu6502-wasm-pc";
import { beforeAll, describe, expect, test } from "vitest";
import { followJump, pressInCode, toggle } from "../src/lib/code-keys";
import { loadLibrary } from "../src/lib/library.svelte";
import { Machine } from "../src/lib/machine.svelte";
import { Page } from "../src/lib/page.svelte";
import { Wrong } from "../src/lib/panels";
import { PcMachine } from "../src/lib/pc.svelte";
import { coloredPc, describeNextPc, notePc } from "../src/lib/pc-words";

/** Where DOS puts a `.COM` program: segment 0742, 0100 into it. */
const START = 0x7520;

/** A paused PC with a program that hasn't begun. */
function paused(...bytes: number[]) {
  const pc = new PcMachine(api, { title: "Test", program: { name: "TEST.COM", bytes: Uint8Array.from(bytes) }, files: [] }, () => 0);
  pc.pause();
  return pc;
}

function keepers() {
  const { name, file, title } = api.dosPrograms().find(({ id }) => id === "keepers-light")!;
  const pc = new PcMachine(api, { title, program: { name, bytes: file }, files: [] }, () => 0);
  pc.pause();
  return pc;
}

const register = (pc: PcMachine, id: string) => pc.panels.registers().find((it) => it.id === id)!;

describe("Addresses", () => {
  test("code goes by the segment that runs, the stack by its own, and the rest by its area", () => {
    const { addresses } = paused(0x90).panels;
    expect(addresses.writeCode(START)).toBe("0742:0100");
    expect(addresses.writeStack(START)).toBe("0742:0100");
    expect(addresses.write(0xa0000)).toBe("A000:0000");
    expect(addresses.write(0xa1234)).toBe("A000:1234");
    expect(addresses.write(0x123456)).toBe("$123456");
  });

  test("all ways to write one lead to the same place", () => {
    const { addresses } = paused(0x90).panels;
    for (const text of ["0742:0100", "742:100", "$7520", "cs:100", " DS:0100 "]) expect(addresses.read(text)).toEqual({ first: START, last: START });
    expect(addresses.read("0742:0100-01FF")).toEqual({ first: START, last: START + 0xff });
    expect(addresses.read("$7520-761F")).toEqual({ first: START, last: START + 0xff });
  });

  test("an address that someone typed still reads as they typed it", () => {
    const { addresses } = paused(0x90).panels;
    addresses.read("A010:0000");
    expect(addresses.write(0xa0100)).toBe("A010:0000");
    expect(addresses.write(0xa0000)).toBe("A000:0000");
    addresses.read("ds:0200");
    expect(addresses.write(0x7620)).toBe("0742:0200");
  });

  test("anything else says what can be typed", () => {
    const { addresses } = paused(0x90).panels;
    for (const text of ["", "here", "0742:", "0742:10000", "1:2:3", "$", "7520"]) expect(() => addresses.read(text), text).toThrow(/Type an address such as 0742:0100/);
    expect(() => addresses.read("$800000")).toThrow(/past the end of memory/);
    expect(() => addresses.read("0742:0200-0100")).toThrow(/ends before it starts/);
  });
});

describe("The processor", () => {
  test("a register changed while paused is what the program goes on with", () => {
    // MOV BX,AX
    const pc = paused(0x89, 0xc3, 0xeb, 0xfe);
    pc.panels.setRegister("eax", 0x12345678);
    expect(register(pc, "eax")).toMatchObject({ value: 0x12345678, digits: 8, quiet: 0, changed: true });
    pc.step("instruction");
    expect(register(pc, "ebx")).toMatchObject({ value: 0x5678, quiet: 4, changed: true });
    expect(register(pc, "ip").value).toBe(0x102);
  });

  test("going back restores the registers and where it is", () => {
    const pc = paused(0xb8, 0x34, 0x12, 0xeb, 0xfe);
    const before = register(pc, "eax").value;
    pc.step("instruction");
    expect(register(pc, "eax").value).toBe(0x1234);
    pc.back();
    expect(register(pc, "eax").value).toBe(before);
    expect(pc.look.at).toBe(START);
  });

  test("a click switches a flag", () => {
    const pc = paused(0x90);
    const carry = () => pc.panels.flags().find(({ letter }) => letter === "C")!.on;
    expect(carry()).toBe(false);
    pc.panels.flipFlag("cf");
    expect(carry()).toBe(true);
    expect(pc.panels.flags().map(({ letter }) => letter).join("")).toBe("ODITSZAPC");
  });

  test("a new IP frees a program that had ended", () => {
    const pc = paused(0xcd, 0x20, 0x90);
    pc.step("instruction", 2);
    expect(pc.lockedUp).toBe(true);
    pc.panels.setRegister("ip", 0x102);
    // The instructions that ended it are in the BIOS.
    pc.panels.setRegister("cs", 0x742);
    expect([pc.lockedUp, pc.look.at]).toEqual([false, START + 2]);
  });
});

describe("What happens next", () => {
  const next = (...bytes: number[]) => paused(...bytes).panels.next();

  test("says what changes", () => {
    expect(next(0xb8, 0x34, 0x12)).toMatchObject({ code: "MOV AX,1234", says: ["AX goes from 0000 to 1234"] });
  });

  test("says what goes to memory, and what was there", () => {
    // INC WORD PTR [0200]
    const { says } = next(0xff, 0x06, 0x00, 0x02);
    expect(says[0]).toBe("changes 0742:0200 from 0000 to 0001");
  });

  test("says which way a jump goes, and why", () => {
    expect(next(0x74, 0x10).says).toEqual(["carries on below, as ZF = 0"]);
    expect(next(0x75, 0x10).says).toEqual(["jumps to 0742:0112, as ZF = 0"]);
  });

  test("says what a program is about to ask for", () => {
    // MOV AH,3Dh; MOV DX,0108h; INT 21h; the name
    const pc = paused(0xb4, 0x3d, 0xba, 0x08, 0x01, 0xcd, 0x21, 0x90, ...new TextEncoder().encode("LEVEL1.DAT\0"));
    pc.step("instruction", 2);
    expect(pc.panels.next().says[0]).toBe("asks DOS to open a file: LEVEL1.DAT, to read");
  });

  test("says what goes on the stack", () => {
    expect(next(0x50).says[0]).toMatch(/^puts 0000 on the stack, at 0742:FFF/);
    expect(next(0xe8, 0x10, 0x00).says).toEqual(expect.arrayContaining(["puts the way back on the stack", "goes to 0742:0113"]));
  });

  test("always has something to say about Keeper's Light", () => {
    const pc = keepers();
    const places = { name: (address: number) => `${address}`, code: (address: number) => `${address}` };
    for (let step = 0; step < 3000; step++) {
      const { code, says } = describeNextPc(pc.computer, places);
      expect(says.length, code).toBeGreaterThan(0);
      expect(says.join(" "), code).not.toMatch(/undefined|NaN|null/);
      pc.computer.run(997);
    }
  });
});

describe("Code", () => {
  const colors = (text: string) => coloredPc(text).filter(({ kind }) => kind).map(({ text, kind }) => `${text} ${kind}`);

  test("colors what jumps, what is in memory and what is a number", () => {
    expect(colors("JMP 0100")).toEqual(["JMP flow", "0100 place"]);
    expect(colors("MOV AX,[BX+SI+0010]")).toEqual(["[BX+SI+0010] variable"]);
    expect(colors("MOV AX,00FF")).toEqual(["00FF number"]);
    expect(colors("MOV DS,AX")).toEqual([]);
    for (const text of ["REP MOVSB", "ADD WORD PTR ES:[DI],BP", "HLT"]) expect(coloredPc(text).map((part) => part.text).join("")).toBe(text);
  });

  test("a register whose name could be a number isn't one", () => {
    expect(colors("ADD AH,CH")).toEqual([]);
    expect(colors("MOV BP,0A")).toEqual(["0A number"]);
  });

  test("notes say a number in decimal, and what a jump goes by", () => {
    expect(notePc("MOV CX,0064", "")).toBe("100");
    expect(notePc("MOV CX,0005", "")).toBe("");
    expect(notePc("JB 0110", "CMP AX,BX")).toBe("if less, CF = 1");
    expect(notePc("JB 0110", "ADD AX,BX")).toBe("if CF = 1");
  });

  test("a place that someone goes to starts a row, and both ways to write it lead there", () => {
    const pc = paused(0xb8, 0x34, 0x12, 0xeb, 0xfb);
    const page = new Page(pc);
    for (const text of ["0742:0100", "$7520"]) {
      page.goToCode(pc.panels.addresses.read(text).first);
      const { listing } = page;
      const row = listing.rowOf(START);
      expect(listing.starts[row]).toBe(START);
      expect(pc.panels.row(listing, row)).toMatchObject({ text: "MOV AX,1234", isCode: true });
      expect(pc.panels.writeRow(listing, START)).toBe("0742:0100");
      expect(page.subject).toBe(START);
      expect(page.targetOf(START + 3)).toBe(START);
    }
  });

  test("moves along with whoever reads, and stays the same until it must move", () => {
    const pc = keepers();
    const page = new Page(pc);
    const first = page.listing;
    expect(page.listing).toBe(first);
    page.code = { line: null, following: false, first: first.starts[first.rows - 10], above: 0, segment: null };
    const second = page.listing;
    expect(second).not.toBe(first);
    expect(second.starts[second.rowOf(page.code.first)]).toBe(page.code.first);
    expect(second.rows - second.rowOf(page.code.first)).toBeGreaterThan(200);
    page.code = { ...page.code, first: second.starts[second.rowOf(page.code.first) + 20] };
    expect(page.listing).toBe(second);
  });

  test("says so when what it showed was read from the wrong byte", () => {
    // JMP over a byte that hides the next instruction: EB 01 B8 90 90 EB FE
    const pc = paused(0xeb, 0x01, 0xb8, 0x90, 0x90, 0xeb, 0xfe);
    const page = new Page(pc);
    expect(page.listing.kinds[START + 3]).toBeUndefined();
    expect(page.listing.note).toBe("");
    pc.step("instruction");
    page.keepUp();
    expect(page.listing.kinds[START + 3]).toBeDefined();
    expect(page.listing.note).toMatch(/read from the wrong byte/);
  });

  test("a line can pause it, by its key too", () => {
    const pc = paused(0x90, 0x90, 0xeb, 0xfd);
    const page = new Page(pc);
    page.goToCode(START + 1);
    const key = (key: string) => pressInCode(pc, page, { key, repeat: false, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false } as KeyboardEvent);
    expect(key("b")).toBe("Will pause at 0742:0101 (in Program).");
    expect(pc.panels.stopsAt(START + 1)).toEqual({ stop: "always", stopsAt: START + 1 });
    pc.resume();
    pc.refresh(0);
    pc.refresh(20);
    expect(pc.panels.why()).toBe("Paused at 0742:0101 (in Program): NOP");
    expect(toggle(pc, START + 1)).toMatch(/no longer/);
    expect([key("t"), key(" "), key("x")]).toEqual([null, "", null]);
  });
});

describe("Breakpoints", () => {
  test("stay when the program starts again, written as someone typed them", () => {
    const pc = keepers();
    pc.panels.addBreakpoint("0836:15BA", "changed", "");
    pc.restart();
    pc.panels.addresses.read("0752:07AB");
    expect(pc.panels.breakpoints().map(({ name }) => name)).toEqual(["0836:15BA"]);
  });

  test("wait for bytes, conditions and requests, in words", () => {
    const pc = paused(0xeb, 0xfe);
    const { panels } = pc;
    panels.addBreakpoint("ds:0200-020F", "changed", "ax = 5");
    panels.addBreakpoint("dos 3d", "run", "");
    panels.addBreakpoint("dos", "run", "");
    panels.addBreakpoint("int 10", "run", "");
    panels.addBreakpoint("0742:0100", "run", "word ds:0200 > 10");
    expect(panels.breakpoints().map(({ name, when }) => `${name}: ${when}`)).toEqual([
      expect.stringMatching(/^[0-9A-F]{4}:[0-9A-F]{4}-[0-9A-F]{4}: When it changes, if AX = 05$/),
      "DOS 3D (open a file): Before it asks",
      "Anything it asks of DOS: Before it asks",
      expect.stringMatching(/^INT 10 \(.*\): Before it asks$/),
      expect.stringMatching(/^0742:0100: Before it runs, if word .* > 10$/),
    ]);
    // Another segment than the one that the code runs in. Both ends are written from it.
    panels.addBreakpoint("1000:0200-020F", "run", "");
    expect(panels.breakpoints().at(-1)!.name).toBe("1000:0200-020F");
    panels.removeBreakpoint(5);
    panels.turnBreakpoint(0, false);
    panels.removeBreakpoint(1);
    expect(panels.breakpoints().map(({ enabled }) => enabled)).toEqual([false, true, true, true]);
  });

  test("say which box is wrong, and why", () => {
    const { panels } = paused(0x90);
    const wrong = (place: string, condition: string) => {
      try {
        panels.addBreakpoint(place, "run", condition);
      } catch (error) {
        return error as Wrong;
      }
    };
    expect(wrong("nowhere", "")).toMatchObject({ box: "place" });
    expect(wrong("0742:0100", "qx = 1")).toMatchObject({ box: "condition", message: expect.stringMatching(/^'?qx/i) });
    expect(panels.breakpoints()).toEqual([]);
  });

  test("say which instruction changed a byte", () => {
    // INC BYTE PTR [0200]
    const pc = paused(0xfe, 0x06, 0x00, 0x02, 0xeb, 0xfe);
    pc.panels.addBreakpoint("ds:0200", "changed", "");
    pc.step("instruction");
    expect(pc.panels.why()).toMatch(/^Paused: 0742:0200 changed from 00 to 01 by INC .*, at 0742:0100\.$/);
  });
});

describe("Requests", () => {
  /** Opens a file that isn't there, again and again. */
  const opens = () => paused(0xb8, 0x00, 0x3d, 0xba, 0x0a, 0x01, 0xcd, 0x21, 0xeb, 0xf6, ...new TextEncoder().encode("LEVEL1.DAT\0"));

  test("says what the program asked for, how that went, and where", () => {
    const pc = opens();
    pc.step("instruction", 5);
    const [{ asked, result, where, address }] = pc.panels.requests();
    expect(asked).toBe("Asked DOS to open a file: LEVEL1.DAT, to read");
    expect(result).toMatch(/no such file|not found|isn't there/i);
    expect([where, address]).toEqual(["0742:0106", START + 6]);
  });

  test("stops right before the program asks for the same again", () => {
    const pc = opens();
    pc.step("instruction", 5);
    const [{ interrupt, number }] = pc.panels.requests();
    expect(pc.toggleRequest(interrupt, number)).toBe(true);
    expect(pc.panels.requests()[0].pauses).toBe(true);
    pc.resume();
    pc.refresh(0);
    pc.refresh(20);
    expect([pc.running, pc.look.at]).toEqual([false, START + 6]);
    expect(pc.panels.why()).toBe("Paused at 0742:0106 (in Program), before it asks DOS to open a file: LEVEL1.DAT, to read.");
    expect(pc.toggleRequest(interrupt, number)).toBe(false);
    expect(pc.breakpoints).toEqual([]);
  });
});

describe("Everything else", () => {
  test("the stack says what goes back where", () => {
    // CALL 0104; HLT; PUSH AX
    const pc = paused(0xe8, 0x01, 0x00, 0xf4, 0x50, 0xeb, 0xfe);
    pc.step("instruction", 2);
    const { rows } = pc.panels.stack();
    expect(rows[0]).toMatchObject({ values: "0000", returnsTo: null });
    expect(rows[1]).toMatchObject({ values: "0103", returnsTo: { address: START + 3, name: "0742:0103" } });
    expect(pc.panels.calls()).toEqual([
      { address: START + 5, where: "0742:0105", what: "now" },
      { address: START, where: "0742:0100", what: "called 0742:0104" },
    ]);
  });

  test("the map has every area, and says where the program is", () => {
    const pc = paused(0x90);
    const map = pc.panels.map(0xa0000);
    expect(map.find(({ isHere }) => isHere)).toMatchObject({ name: "Program", from: "0752:0000" });
    expect(map.find(({ isChosen }) => isChosen)).toMatchObject({ from: "A000:0000", size: "128 KB", share: 0.125 });
    expect(map.at(-1)).toMatchObject({ from: "$100000", share: 0 });
  });

  test("the chips are in words", () => {
    const pc = keepers();
    pc.computer.run(20_000_000);
    const facts = Object.fromEntries(pc.panels.chips().map(({ name, facts }) => [name, facts.map(({ text }) => text).join("; ")]));
    expect(Object.keys(facts)).toEqual(["Video card", "Timer", "Interrupt chip", "Keyboard"]);
    expect(facts["Video card"]).toMatch(/^Graphics, in 320 by 200 dots/);
    expect(facts["Timer"]).toMatch(/50\.0 times a second/);
    expect(paused(0x90).panels.chips()[0].facts[0].text).toBe("Text, 25 lines of 80, in 720 by 400 dots");
  });

  test("a byte can be changed, and the ROM can't", () => {
    const pc = paused(0x90);
    pc.setByte(0x8000, 0x42);
    expect([pc.computer.peek(0x8000), pc.problem]).toEqual([0x42, ""]);
    expect(pc.panels.describeByte(0xa0000)).toMatch(/screen/i);
  });
});

describe("The page", () => {
  let machine: Machine;
  beforeAll(async () => {
    machine = new Machine(() => 0);
    await loadLibrary();
  });

  test("shows either computer, and each keeps its own panes", () => {
    const page = new Page(machine);
    page.view = "inside";
    const ids = () => JSON.stringify(page.layout.body);
    const before = ids();
    const pc = keepers();
    page.turnOn(pc);
    expect(page.listing.starts[page.listing.rowOf(pc.look.at)]).toBe(pc.look.at);
    expect([page.routine.blocks, page.uses.size]).toEqual([[], 0]);
    expect(page.address).toBe("#view=inside");
    page.move({ panel: "chips" }, { beside: null, side: "left" });
    expect(page.isArranged).toBe(true);
    page.turnOn(machine);
    expect(page.isArranged).toBe(false);
    expect(ids()).toBe(before);
    page.turnOn(pc);
    expect(page.isArranged).toBe(true);
  });

  test("a PC explains what is as true of it, and nothing that isn't", () => {
    const { panels } = paused(0x90);
    expect(panels.explain({ kind: "entry", id: "debugger/breakpoint" })?.name).toBeTruthy();
    expect(panels.explain({ kind: "entry", id: "debugger/requests" })).not.toBeNull();
    for (const id of ["register/a", "debugger/registers", "debugger/map", "idea/cycle"]) expect(panels.explain({ kind: "entry", id }), id).toBeNull();
    expect(panels.explain({ kind: "instruction", at: START })).toBeNull();
  });
});

describe("More than one segment", () => {
  /** With a page on a PC that is paused before this. */
  function reading(...bytes: number[]) {
    const pc = paused(...bytes);
    return { pc, page: new Page(pc), panels: pc.panels };
  }
  /** What the code panel does to show where someone goes: put it a few lines down. */
  const settle = (page: Page) => {
    const { starts, segment } = page.listing;
    page.code = { ...page.code, first: starts[Math.max(0, page.listing.rowOf(page.wanted!) - 5)], segment: segment! };
    page.wanted = null;
  };
  const shown = (page: Page, panels: PcMachine["panels"], address: number) => panels.writeRow(page.listing, address);

  test("nobody can go to code where no segment reaches, from anywhere", () => {
    const { page, panels } = reading(0x90);
    const before = page.code;
    expect(panels.whyNoCode(0x200000)).toBe("No program for 16 bits can run there. Memory shows what is at $200000.");
    expect(panels.whyNoCode(0x10ffef)).toBe("");
    page.goToCode(0x200000);
    expect(page.code).toEqual(before);
    expect(page.canGoBack).toBe(false);
    expect(page.listing.rows).toBeGreaterThan(0);
    panels.addBreakpoint("$200000", "run", "");
    expect(panels.breakpoints()[0]).toMatchObject({ name: "$200000", place: { address: 0x200000, isCode: false } });
  });

  test("the code stays in the segment that someone typed, and goes back to the one before", () => {
    const { page, panels } = reading(0x90);
    const { first } = panels.addresses.read("0752:0100");
    page.goToCode(first);
    settle(page);
    expect(shown(page, panels, first)).toBe("0752:0100");
    page.goToCode(panels.addresses.read("0742:0100").first);
    settle(page);
    expect(shown(page, panels, first)).toBe("0742:0200");
    page.goBack();
    expect(shown(page, panels, first)).toBe("0752:0100");
    page.follow();
    expect(shown(page, panels, START)).toBe("0742:0100");
  });

  test("a jump to another segment leads into that one", () => {
    const { pc, page, panels } = reading(0x9a, 0x00, 0x00, 0x52, 0x07); // CALL 0752:0000
    page.goToCode(START);
    settle(page);
    expect(followJump(pc, page)).toBe("Now at 0752:0000 (in Program).");
    settle(page);
    expect(page.code.line).toBe(0x7520);
    expect(shown(page, panels, 0x7520)).toBe("0752:0000");
  });

  test("the stack has each return address where the call left it", () => {
    // CALL with a 32-bit offset, and CALL FAR with one
    const near = paused(0x66, 0xe8, 0, 0, 0, 0);
    near.setRegister("esp", 0xfffe);
    near.step("instruction");
    expect(near.panels.stack().rows[0]).toMatchObject({ values: "00000106", returnsTo: { address: START + 6 } });
    const far = paused(0x66, 0x9a, 0x40, 0x01, 0, 0, 0x42, 0x07);
    far.step("instruction");
    expect(far.panels.stack().rows[0]).toMatchObject({ values: "0742:00000108", returnsTo: { address: START + 8 } });
    // And from the bottom of the segment on to its top
    const wrapped = paused(0xe8, 0, 0);
    wrapped.setRegister("esp", 0);
    wrapped.step("instruction");
    expect(wrapped.panels.stack().rows[0]).toMatchObject({ values: "0103", returnsTo: { address: START + 3 } });
  });

  test("nobody can name an address yet, as a DOS program has nowhere to keep that", () => {
    const { pc, page } = reading(0x90);
    page.goToCode(START);
    for (const key of ["n", ";", "x"]) expect(pressInCode(pc, page, { key } as KeyboardEvent), key).toBeNull();
    page.note(START, "name");
    expect(page.noting).toBeNull();
  });
});
