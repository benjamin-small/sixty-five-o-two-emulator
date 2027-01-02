import type { Value } from "@benjamin-small/browser-terminal";
import type { When } from "./breakpoints";
import { type Command, type Context, moving, readByte, readCount, readLength, sentenceOf } from "./console";
import { hex2 } from "./hex";
import { loadLibrary } from "./library.svelte";
import { written } from "./panels-pc";
import type { PcMachine } from "./pc.svelte";
import { PC_FLAGS, SEGMENTS, WIDE } from "./pc-words";

const ROW = 16;
/** As much as an offset can reach. */
const MOST_BYTES = 0x1_0000;
const BYTE_WHENS: When[] = ["read", "written", "changed"];

const address = { name: "address", shape: "str", desc: "Such as 0742:0100, ds:0080, $7520, or 0100 for an offset in the code" } as const;
const place = { ...address, desc: "An address, or the first and last of several: ds:0200-02ff. For a request: dos 3d, or int 10" };
const count = (what: string) => ({ name: "count", shape: "str", desc: `How many ${what}, as an ordinary number` }) as const;

/** What the other computers' commands are about, for those that mean nothing on a PC. */
const NOT_HERE: Record<string, string> = {
  tick: "One instruction is the smallest step of this PC. Type step.",
  speed: "Choose a PC's speed with Speed on the page. Its chips keep time by it, so it only has a few.",
  source: "There is only source for the programs of the C64 and the NES so far.",
  uses: "Nothing looks for what uses an address in a PC's programs yet. To catch it when it happens: break ds:0080 read",
  blocks: "Nothing finds the routines of a PC's programs yet. To read the code: dis",
  hot: "Nothing finds the routines of a PC's programs yet, so there are none to time.",
  names: "A PC's programs have no names here. Use addresses.",
  name: "Nothing keeps names for a PC's programs yet. Use addresses.",
  note: "Nothing keeps comments on a PC's programs yet.",
  banks: "This is about the cartridge in an NES. A PC has none. To see what is where: areas",
  switches: "This is about the cartridge in an NES. A PC has none.",
  voices: "The PC here has no sound yet.",
  writes: "The PC here has no sound yet.",
  line: "This is about the C64's video chip. A PC is running.",
  sprites: "This is about the C64's video chip. A PC's video card has no sprites.",
};

/** The commands for looking into a PC and changing it. They have the words of `emu6502 dos debug`. */
export function pcCommands(machine: PcMachine): Command[] {
  const { panels } = machine;
  const { addresses } = panels;
  const now = () => registers(machine);
  const where = (text: string) => {
    const { first, last } = addresses.read(far(text));
    if (first !== last) throw new Error("That works for one address at a time.");
    return first;
  };

  return [
    ...moving(machine, { registers: now, where }),
    {
      name: "jump", short: "j", summary: "Carry on from another address",
      required: [address],
      run([to]) {
        machine.jumpTo(where(to));
        return now();
      },
    },
    {
      name: "reset", summary: "Start the program again",
      run() {
        machine.restart();
        return [];
      },
    },

    // Typing
    {
      name: "type", summary: "Type a line for the program, and Enter",
      rest: { name: "text", shape: "str", desc: "What to type. Put it in quotes to keep its spaces" },
      run: (words, { say }) => press(machine, `${words.join(" ")}\n`, say),
    },
    {
      name: "key", summary: "Type without Enter, for a program that waits for one key",
      required: [{ name: "text", shape: "str", desc: "One character or several" }],
      run: ([text], { say }) => press(machine, text, say),
    },

    // Looking
    { name: "regs", short: "r", summary: "Registers, flags and the next instruction", run: now },
    {
      name: "next", short: "n", summary: "What the next instruction will do, before it does",
      run(_, { say }) {
        if (machine.lockedUp) say(machine.ending);
        else {
          const { code, says } = panels.next();
          say(`${code}: ${says.join(", ") || "nothing changes"}.`);
        }
        return [];
      },
    },
    {
      name: "explain", summary: "What a part of this debugger is for",
      rest: { name: "name", shape: "str", desc: "Such as breakpoint or requests" },
      async run(words, { say }) {
        const { facts } = await loadLibrary();
        const entry = words.length > 0 ? facts.entry(words.join(" ")) : null;
        if (!entry || !panels.explain({ kind: "entry", id: entry.id })) {
          throw new Error("Only the debugger itself is explained for a PC so far, such as: explain breakpoint. Type next for what an instruction does.");
        }
        facts.describe(entry.id).forEach(say);
        return [];
      },
    },
    {
      name: "mem", short: "m", summary: "Memory",
      required: [address], optional: [count("bytes, or 64")],
      run: ([start, length]) => memory(machine, where(start), Math.min(readCount(length, 64), MOST_BYTES)),
    },
    {
      name: "dis", short: "d", summary: "Assembly, from the next instruction or an address",
      optional: [address, count("instructions, or 10")],
      run([start, length]) {
        const from = start === undefined ? machine.computer.currentInstruction() : where(start);
        return machine.computer.disassemble(from, readLength(length, 10), panels.segmentOf(from)).map(({ address, segment, bytes, text }) => ({
          address: written(segment, address), bytes: Array.from(bytes, hex2).join(" "), code: text,
        }));
      },
    },
    {
      name: "stack", summary: "What is on the stack, last thing pushed first",
      run: () => panels.stack().rows.map(({ address, values, returnsTo, note }) => ({
        address: addresses.writeStack(address), value: values, returns_to: returnsTo?.name ?? note,
      })),
    },
    {
      name: "calls", summary: "The calls that led here, latest first",
      run(_, { say }) {
        const calls = panels.calls().slice(1);
        if (calls.length === 0) say("Nothing called this.");
        return calls.map(({ where, what }) => ({ at: where, then: what }));
      },
    },
    {
      name: "requests", summary: "What the program asked of DOS and the BIOS, latest first",
      run(_, { say }) {
        const requests = panels.requests();
        if (requests.length === 0) say("The program has asked for nothing yet.");
        return requests.map(({ where, asked, result, times }) => ({ at: where, asked: asked.replace(/^Asked /, ""), result, times }));
      },
    },
    {
      name: "files", summary: "The files that the program can use",
      run: () => machine.files.map(({ name, length, is_changed }) => ({ name, bytes: length, changed: is_changed ? "yes" : "" })),
    },
    {
      name: "areas", summary: "What each part of memory is for",
      run: () => panels.map(-1).map(({ from, size, name, isHere }) => ({ from, size, is: name, here: isHere ? "yes" : "" })),
    },

    // Changing
    {
      name: "set", summary: "Change a register such as ax, al, eax, ds or ip, or a flag as 0 or 1: cf pf af zf sf tf if df of",
      required: [
        { name: "name", shape: "str", desc: "A register or a flag" },
        { name: "value", shape: "str", desc: "Hexadecimal, or 0 or 1" },
      ],
      completes: "register",
      run([name, value]) {
        machine.changeRegister(name, valueFor(machine, name, value));
        return now();
      },
    },
    {
      name: "poke", summary: "Change memory, one byte or several in a row",
      required: [address, { name: "byte", shape: "str", desc: "Hexadecimal, 00 to FF" }],
      rest: { name: "bytes", shape: "str", desc: "More, for the addresses after it" },
      run([start, ...texts], { say }) {
        // Read all of them first, so that a mistake changes nothing.
        const from = where(start);
        const bytes = texts.map(readByte);
        if (from + bytes.length > addresses.size) throw new Error("That would run past the end of memory.");
        const problem = bytes.map((byte, index) => machine.changeByte(from + index, byte)).find(Boolean);
        if (problem) say(problem);
        return memory(machine, from, bytes.length);
      },
    },

    // Stopping
    {
      name: "break", short: "b", summary: "Pause at an address or before a request, or list what will pause it",
      optional: [place], rest: { name: "when", shape: "str", desc: "read, written or changed, for a byte. Then if, and a check in quotes: if 'ax = 5'" },
      run(words, { say }) {
        if (words.length > 0) {
          add(machine, words, null, say);
          return [];
        }
        const rows = panels.breakpoints();
        if (rows.length === 0) say("Nothing will pause it.");
        return rows.map(({ name, when, hits, enabled }) => ({ pauses: when.toLowerCase(), for: name, times: hits, on: enabled ? "yes" : "no" }));
      },
    },
    {
      name: "watch", summary: "Pause when a byte changes, and say what changed it",
      required: [address], rest: { name: "condition", shape: "str", desc: "if, then a check in quotes: if 'ax = 5'" },
      run(words, { say }) {
        if (panels.readAsked(split(words).place)) throw new Error("Only an address can be watched. For a request, use break.");
        add(machine, words, "changed", say);
        return [];
      },
    },
    ...(
      [
        ["off", "Stop pausing for something, but keep it in the list", (name) => `Will no longer pause for ${name} until you turn it on.`],
        ["on", "Pause again for something that is off", (name) => `Will pause for ${name} again.`],
        ["delete", "Stop pausing for something", (name) => `Will no longer pause for ${name}.`],
      ] as [string, string, (name: string) => string][]
    ).map(([name, summary, promise]): Command => ({
      name, summary, required: [place], rest: { name: "number", shape: "str", desc: "The rest of a request, such as 3d" },
      run(words, { say }) {
        const text = words.join(" ");
        const found = panels.find(asPlace(machine, text));
        if (found.length === 0) throw new Error(`Nothing pauses for ${text}. Type break to see what does.`);
        say(promise(sentenceOf(panels.breakpoints()[found[0]].name)));
        // From the last, as each that goes moves those after it.
        for (const index of found.reverse()) {
          if (name === "delete") panels.removeBreakpoint(index);
          else panels.turnBreakpoint(index, name === "on");
        }
        return [];
      },
    })),

    ...Object.entries(NOT_HERE).map(([name, why]): Command => ({
      name, summary: "Not for a PC", rest: { name: "words", shape: "str", desc: "Anything" },
      run() {
        throw new Error(why);
      },
    })),
  ];
}

/** The names that `set` knows. */
export const PC_NAMES = [
  ...WIDE.flatMap((name) => [name.slice(1), name]), "al", "ah", "bl", "bh", "cl", "ch", "dl", "dh", ...SEGMENTS, "ip",
  ...PC_FLAGS.map(([id]) => id),
];

/** As in the command line tool, four digits are an offset in the code. */
const far = (text: string) => (/^[0-9a-f]{1,4}(-|$)/i.test(text) ? `cs:${text}` : text);

/** A breakpoint's place, which may be a request. */
const asPlace = ({ panels }: PcMachine, text: string) => (panels.readAsked(text) ? text : far(text));

/** Cut what follows `break` into where, when and a condition. */
function split(words: string[]): { place: string; when: When | null; rest: string[] } {
  const end = words.findIndex((word) => word === "if" || BYTE_WHENS.includes(word as When));
  const [before, after] = end < 0 ? [words, []] : [words.slice(0, end), words.slice(end)];
  const when = BYTE_WHENS.find((when) => when === after[0]) ?? null;
  return { place: before.join(" "), when, rest: when ? after.slice(1) : after };
}

function add(machine: PcMachine, words: string[], usual: When | null, say: Context["say"]): void {
  const { place, when, rest } = split(words);
  const [first, ...check] = rest;
  if (first !== undefined && first !== "if") throw new Error(`'${first}' should be if. Type help break to see.`);
  if (first === "if" && check.length === 0) throw new Error("What should it check? Type if, then for example 'ax = 5'.");
  const { panels } = machine;
  const text = asPlace(machine, place);
  if (when && panels.readAsked(place)) throw new Error(`A request can't be ${when}. Leave that out to pause before the program asks.`);
  panels.addBreakpoint(text, usual ?? when ?? "run", check.join(" "));
  const it = panels.breakpoints()[panels.find(text, usual ?? when ?? "run")[0]];
  say(`Will pause for ${sentenceOf(it.name)}: ${sentenceOf(it.when)}.`);
}

/** Read a value for a register or a flag. A condition knows how large each may be. */
function valueFor(machine: PcMachine, name: string, value: string): number {
  if (!PC_NAMES.includes(name.toLowerCase())) throw new Error(`There is no register or flag called '${name}'.`);
  return machine.readCondition(`${name} = ${value}`).value;
}

function press(machine: PcMachine, text: string, say: Context["say"]): Value {
  machine.type(text);
  say("The program gets that when it reads.");
  return [];
}

function registers(machine: PcMachine): Value {
  const { panels } = machine;
  return {
    ...Object.fromEntries(panels.registers().map(({ id, value, digits }) => [id, value.toString(16).toUpperCase().padStart(digits, "0")])),
    flags: panels.flags().map(({ letter, on }) => (on ? letter : "-")).join(""),
    next: machine.lockedUp ? "ended" : panels.next().code,
    where: panels.describePlace(machine.look.at),
  };
}

/** Rows of 16 bytes, with their characters. */
function memory({ computer, panels }: PcMachine, start: number, length: number): Value {
  const { size, write } = panels.addresses;
  const bytes = Array.from(computer.peekRange(start, Math.min(length, size - start)));
  return Array.from({ length: Math.ceil(bytes.length / ROW) }, (_, row) => {
    const some = bytes.slice(row * ROW, (row + 1) * ROW);
    return {
      address: write(start + row * ROW),
      bytes: some.map(hex2).join(" "),
      text: some.map((byte) => (byte >= 0x20 && byte <= 0x7e ? String.fromCharCode(byte) : ".")).join(""),
    };
  });
}
