import type { CommandCtx, CommandSpec, PosArg, Value } from "@benjamin-small/browser-terminal";
import type { Breakpoint, BusCycle, FlagsState, Line } from "emu6502-wasm";
import {
  describeCondition, describeGoal, describePlace, describeRange, promise, readCondition, readRange, WHENS, type When,
} from "./breakpoints";
import { hex2, hex4, parseHex } from "./hex";
import { named } from "./listing";
import type { Machine, RegisterName } from "./machine.svelte";
import { stackEntries } from "./stack";

/** One of the console's commands. */
export interface Command extends CommandSpec {
  summary: string;
  /** A quicker way to type it. */
  short?: string;
  /** What the first word is, so that Tab can finish it. */
  completes?: "address" | "register" | "name";
  /**
   * What it does with the words after it. Returns rows for a table, so that
   * the console's own filters work on them. Talk to people through `say`.
   */
  run(words: string[], context: Context): Value | Promise<Value>;
}

export interface Context {
  /** Print a line that isn't part of the result. */
  say(line: string): void;
  /** Whether someone pressed Ctrl-C. */
  signal: Pick<AbortSignal, "aborted">;
}

const ALL = 0x10000;
const ROW = 16;
/** Longer lists than this would be slow to print and no use to read. */
const LONGEST_LIST = 1000;
/** How many bus cycles the C64 can look back on. */
const CYCLES_REMEMBERED = 256;
/** How many steps to take before letting the page catch up. */
const STEPS_AT_ONCE = 5000;

const FLAGS: Record<string, keyof FlagsState> = {
  n: "negative", v: "overflow", d: "decimal", i: "interrupt_disable", z: "zero", c: "carry",
};
const REGISTERS: RegisterName[] = ["a", "x", "y", "sp", "pc"];
const LINES = ["irq", "nmi", "rdy"] as const;

const NO_CALLER = "Nothing called this, so there is nothing to go back to.";

const address: PosArg = { name: "address", shape: "str", desc: "A name, or hexadecimal without a $" };
const range: PosArg = { ...address, desc: "A name, hexadecimal without a $, or the first and last of several: 0200-02ff" };
const condition: PosArg = { name: "condition", shape: "str", desc: "if, then a check in quotes: if 'x = 5'" };
/** What can happen to a byte. */
const BYTE_WHENS: When[] = ["read", "written", "changed"];
const count = (what: string): PosArg => ({ name: "count", shape: "str", desc: `How many ${what}, as an ordinary number` });

/** The commands for looking into a machine and changing it. */
export function commands(machine: Machine): Command[] {
  const where = (text: string) => findAddress(machine, text);
  const place = (at: number) => describePlace(machine, at);

  return [
    // Moving
    {
      name: "step", short: "s", summary: "Pause, then run one instruction or several",
      optional: [count("instructions")],
      async run(words, { signal }) {
        let left = readCount(words[0], 1);
        machine.pause();
        while (left > 0 && !machine.lockedUp && !signal.aborted) {
          const now = Math.min(left, STEPS_AT_ONCE);
          machine.step("instruction", now);
          if (machine.stop) break;
          left -= now;
          if (left > 0) await new Promise((next) => setTimeout(next));
        }
        return registers(machine);
      },
    },
    {
      name: "tick", short: "t", summary: "Pause, then run one clock cycle or several, and list them",
      optional: [count("cycles")],
      run(words) {
        let left = readLength(words[0], 1);
        const cycles: BusCycle[] = [];
        machine.pause();
        while (left > 0 && !machine.lockedUp) {
          const before = machine.c64.cpu.cycles;
          const now = Math.min(left, CYCLES_REMEMBERED);
          machine.step("cycle", now);
          left -= now;
          // Fewer than asked for, if something stopped it.
          cycles.push(...machine.c64.recentCycles(machine.c64.cpu.cycles - before));
          if (machine.stop) break;
        }
        return cycles.map(({ cycle, address, value, is_write, purpose }) => ({
          cycle, address: hex4(address), value: hex2(value), does: is_write ? "write" : "read", purpose,
        }));
      },
    },
    {
      name: "over", short: "o", summary: "Run one instruction, or a whole routine if it calls one",
      run(_, { say }) {
        machine.stepOver();
        return arrived(machine, say);
      },
    },
    {
      name: "out", summary: "Run until this routine returns",
      run(_, { say }) {
        if (!machine.stepOut()) throw new Error(NO_CALLER);
        return arrived(machine, say);
      },
    },
    {
      name: "until", short: "u", summary: "Run to an address, or once around to it from there",
      required: [address], completes: "address",
      run([to], { say }) {
        machine.runTo(where(to));
        return arrived(machine, say);
      },
    },
    {
      name: "back", summary: "Go back one instruction or several",
      optional: [count("instructions")],
      run([text], { say }) {
        const wanted = readCount(text, 1);
        const went = machine.back(wanted);
        if (went === 0 && wanted > 0) throw new Error("There is nothing further back.");
        if (went < wanted) say(`Went back ${went}, which is as far as it goes.`);
        return registers(machine);
      },
    },
    {
      name: "continue", short: "c", summary: "Carry on. The prompt comes straight back",
      run(_, { say }) {
        if (machine.lockedUp) throw new Error("The processor has locked up. Use jump or reset to free it.");
        if (machine.running) say("It is already running.");
        else machine.resume();
        return [];
      },
    },
    {
      name: "pause", summary: "Pause",
      run() {
        machine.pause();
        return registers(machine);
      },
    },
    {
      name: "jump", short: "j", summary: "Carry on from another address",
      required: [address], completes: "address",
      run([to]) {
        machine.changeRegister("pc", where(to));
        return registers(machine);
      },
    },
    {
      name: "reset", summary: "Press the C64's reset button, which leads to its prompt",
      run(_, { say }) {
        machine.pressReset();
        // The processor has yet to find out where to start.
        if (!machine.running) machine.step("instruction");
        if (machine.program) say(`The page's Restart button brings back ${machine.title}.`);
        return registers(machine);
      },
    },

    // Looking
    {
      name: "regs", short: "r", summary: "Registers, flags and the next instruction",
      run: () => registers(machine),
    },
    {
      name: "mem", short: "m", summary: "Memory",
      required: [address], optional: [count("bytes, or 64")], completes: "address",
      run: ([start, length]) => memory(machine, where(start), Math.min(readCount(length, 64), ALL)),
    },
    {
      name: "dis", short: "d", summary: "Assembly, from the next instruction or an address",
      optional: [address, count("instructions, or 10")], completes: "address",
      run([start, length]) {
        const from = start === undefined ? machine.c64.currentInstruction() : where(start);
        return machine.c64.disassemble(from, readLength(length, 10)).map((line) => instruction(machine, line));
      },
    },
    {
      name: "stack", summary: "What is on the stack, last thing pushed first",
      run(_, { say }) {
        const entries = stackEntries(machine.c64, machine.names, 256);
        if (entries.length === 0) say("The stack is empty.");
        return entries.map(({ address, value, returnsTo }) => ({
          address: hex4(address),
          value: hex2(value),
          returns_to: returnsTo ? place(returnsTo.address) : "",
        }));
      },
    },
    {
      name: "calls", summary: "The calls that led here, latest first",
      run(_, { say }) {
        const { calls } = machine.c64;
        if (calls.length === 0) say("Nothing called this.");
        return calls.reverse().map(({ from, to, kind }) => ({
          at: place(from),
          code: named(machine.c64.disassemble(from, 1)[0], machine.names).text,
          then: kind === "subroutine" || kind === "brk" ? "called" : `interrupted (${kind.toUpperCase()})`,
          to: place(to),
        }));
      },
    },
    {
      name: "hot", summary: "Routines by their share of the time",
      run: () =>
        machine.profile
          .busiest(Infinity)
          .map(({ name, share }) => ({ routine: name, percent: Math.round(share * 1000) / 10 })),
    },
    {
      name: "names", summary: "Routines and variables, or those with some text in their name",
      optional: [{ name: "text", shape: "str", desc: "Part of a name" }], completes: "name",
      run([text = ""], { say }) {
        const all = machine.names.all();
        if (all.length === 0) say("Only the page's own programs have names. Use addresses for this one.");
        return all
          .filter((name) => name.toLowerCase().includes(text.toLowerCase()))
          .map((name) => {
            const at = machine.names.find(name)!;
            return { name, address: hex4(at), kind: machine.names.inProgram(at) ? "program" : "variable" };
          });
      },
    },

    // Changing
    {
      name: "set", summary: "Change a register: a x y sp pc, or n v d i z c irq nmi rdy as 0 or 1",
      required: [
        { name: "name", shape: "str", desc: "A register, flag or line into the processor" },
        { name: "value", shape: "str", desc: "Hexadecimal, or 0 or 1" },
      ],
      completes: "register",
      run([name, value]) {
        set(machine, name.toLowerCase(), value);
        return registers(machine);
      },
    },
    {
      name: "poke", summary: "Change memory, one byte or several in a row",
      required: [address, { name: "byte", shape: "str", desc: "Hexadecimal, 00 to FF" }],
      rest: { name: "bytes", shape: "str", desc: "More, for the addresses after it" },
      completes: "address",
      run([start, ...texts], { say }) {
        // Read all of them first, so that a mistake changes nothing.
        const from = where(start);
        const bytes = texts.map(readByte);
        if (from + bytes.length > ALL) throw new Error("That would run past the end of memory at FFFF.");
        const problems = bytes.map((byte, index) => machine.changeByte(from + index, byte));
        const problem = problems.find(Boolean);
        if (problem) say(problem);
        return memory(machine, from, bytes.length);
      },
    },

    // Stopping
    {
      name: "break", short: "b", summary: "Pause at an address, or list what will pause it",
      optional: [range, { name: "when", shape: "str", desc: "read, written or changed, for a byte. Otherwise, before it runs" }],
      rest: condition, completes: "address",
      run([at, ...rest], { say }) {
        if (at !== undefined) {
          const when = BYTE_WHENS.find((when) => when === rest[0]);
          add(machine, at, when ?? "run", when ? rest.slice(1) : rest, say);
          return [];
        }
        const { c64, breakpoints, names } = machine;
        if (breakpoints.length === 0) say("Nothing will pause it.");
        return breakpoints.map((it) => ({
          pauses: it.when === "run" ? "at" : WHENS[it.when],
          address: it.first === it.last ? hex4(it.first) : describeRange(names, it),
          name: names.at(it.first),
          now: it.when === "run" ? named(c64.disassemble(it.first, 1)[0], names).text : hex2(c64.peek(it.first)),
          only_if: it.condition ? describeCondition(names, it.condition) : "",
          times: it.hits,
          on: it.enabled ? "yes" : "no",
        }));
      },
    },
    {
      name: "watch", summary: "Pause when a byte changes, and say what changed it",
      required: [range], rest: condition, completes: "address",
      run([at, ...rest], { say }) {
        add(machine, at, "changed", rest, say);
        return [];
      },
    },
    {
      name: "off", summary: "Stop pausing for an address, but keep it in the list",
      required: [range], completes: "address",
      run([at], { say }) {
        const place = change(machine, at, (it) => ({ ...it, enabled: false }));
        say(`Will no longer pause for ${place} until you turn it on.`);
        return [];
      },
    },
    {
      name: "on", summary: "Pause again for an address that is off",
      required: [range], completes: "address",
      run([at], { say }) {
        const place = change(machine, at, (it) => ({ ...it, enabled: true }));
        say(`Will pause for ${place} again.`);
        return [];
      },
    },
    {
      name: "delete", summary: "Stop pausing for an address",
      required: [range], completes: "address",
      run([at], { say }) {
        const place = change(machine, at, () => null);
        say(`Will no longer pause for ${place}.`);
        return [];
      },
    },
  ];
}

/** Where a step ended, or what it is still waiting for. */
function arrived(machine: Machine, say: Context["say"]): Value {
  if (!machine.goal) return registers(machine);
  say(`${describeGoal(machine, machine.goal)} Type pause to give up.`);
  return [];
}

/** Add a breakpoint. The words after its address may be a condition. */
function add(machine: Machine, at: string, when: When, words: string[], say: Context["say"]): void {
  const [first, ...rest] = words;
  if (first !== undefined && first !== "if") {
    throw new Error(`'${first}' should be ${when === "run" ? "read, written, changed or " : ""}if. Type help break to see.`);
  }
  if (first === "if" && rest.length === 0) throw new Error("What should it check? Type if, then for example 'x = 5'.");
  const place = readRange(machine.names, at);
  const condition = first === "if" ? readCondition(machine, rest.join(" ")) : null;
  machine.addBreakpoint({ ...place, when, condition });
  const now = when === "changed" && place.first === place.last ? ` from ${hex2(machine.c64.peek(place.first))}` : "";
  const only = condition ? `, if ${describeCondition(machine.names, condition)}` : "";
  say(`${promise(machine, { ...place, when })}${now}${only}.`);
}

/** Change or remove every breakpoint at a place. Returns the place, in words. */
function change(machine: Machine, at: string, act: (it: Breakpoint) => Breakpoint | null): string {
  const { first, last } = readRange(machine.names, at);
  const isHere = (it: Breakpoint) => it.first === first && it.last === last;
  const place = first === last ? describePlace(machine, first) : describeRange(machine.names, { first, last });
  const all = machine.breakpoints;
  if (!all.some(isHere)) throw new Error(`Nothing pauses at ${place}. Type break to see what does.`);
  machine.breakpoints = all.map((it) => (isHere(it) ? act(it) : it)).filter((it) => it !== null);
  return place;
}

/** Everything browser-terminal needs from us, one call at a time. */
interface Terminal {
  registerCommand(
    spec: CommandSpec,
    run: (args: { positionals: Value[] }, input: Value, context: Pick<CommandCtx, "log" | "signal">) => unknown,
  ): void;
}

/** Give the console our commands, under their short names too. */
export function register(terminal: Terminal, machine: Machine): void {
  for (const { run, short, completes, ...spec } of commands(machine)) {
    const act = (args: { positionals: Value[] }, _: Value, { log, signal }: Pick<CommandCtx, "log" | "signal">) =>
      run(args.positionals.map(String), { say: log, signal });
    terminal.registerCommand(spec, act);
    if (short) terminal.registerCommand({ ...spec, name: short, summary: `Short for ${spec.name}` }, act);
  }
}

/** What Tab could finish a word with. */
export function complete(machine: Machine, command: string, wordsBefore: number): string[] {
  if (wordsBefore > 0) return [];
  const found = commands(machine).find(({ name, short }) => name === command || short === command);
  if (found?.completes === "register") return [...REGISTERS, ...Object.keys(FLAGS), ...LINES];
  return found?.completes ? machine.names.all() : [];
}

/** Commands worth trying in what is running now. */
export function suggestions(machine: Machine): string {
  const examples = machine.program?.suggestions ?? ["regs", "mem d020 1"];
  return `Try: ${[...examples, "hot | head 5"].join("       ")}`;
}

/** What to say when the console first opens. */
export function greeting(machine: Machine): string {
  return [
    `This is the C64 on the page. ${suggestions(machine)}`,
    "Addresses are hexadecimal, without a $: d020, not $d020. Tab finishes names. Type help for more, or Escape to leave.",
  ].join("\n");
}

function findAddress(machine: Machine, text: string): number {
  const { first, last } = readRange(machine.names, text);
  if (first !== last) throw new Error("That works for one address at a time.");
  return first;
}

function readByte(text: string): number {
  const value = parseHex(text, 2);
  if (value === null) throw new Error(`'${text}' is not a hexadecimal byte from 00 to FF.`);
  return value;
}

function readCount(text: string | undefined, usual: number): number {
  if (text === undefined) return usual;
  if (!/^\d+$/.test(text)) throw new Error(`'${text}' is not a count, such as 10.`);
  return Number(text);
}

function readLength(text: string | undefined, usual: number): number {
  const length = readCount(text, usual);
  if (length > LONGEST_LIST) throw new Error(`${text} is too many to list. Ask for up to ${LONGEST_LIST}.`);
  return length;
}

function set(machine: Machine, name: string, value: string): void {
  const register = REGISTERS.find((register) => register === name);
  if (register) {
    machine.changeRegister(register, register === "pc" ? findAddress(machine, value) : readByte(value));
    return;
  }
  const line = LINES.find((line) => line === name);
  const flag = Object.hasOwn(FLAGS, name) ? FLAGS[name] : undefined;
  if (!line && !flag) throw new Error(`There is no register or flag called '${name}'.`);
  if (value !== "0" && value !== "1") throw new Error(`${name} can only be 0 or 1.`);
  if (flag) machine.changeFlag(flag, value === "1");
  else machine.c64.change({ cpu: { [line!]: value === "1" } });
}

/** The registers, and what the processor will do next. */
function registers({ c64, names }: Machine): Value {
  const { cpu } = c64;
  const next = c64.nextInstruction();
  const at = c64.currentInstruction();
  let doing: string;
  if (cpu.current.stage === "Jammed") doing = "locked up";
  else if (cpu.current.servicing) doing = `service ${cpu.current.servicing} interrupt`;
  else if (next === undefined) doing = `partway through ${cpu.current.opcode.mnemonic}`;
  else doing = named(c64.disassemble(next, 1)[0], names).text;
  return {
    a: hex2(cpu.a),
    x: hex2(cpu.x),
    y: hex2(cpu.y),
    sp: hex2(cpu.sp),
    pc: hex4(cpu.pc),
    flags: Object.entries(FLAGS).map(([letter, flag]) => (cpu.flags[flag] ? letter.toUpperCase() : "-")).join(""),
    next: doing,
    where: names.whereIs(at, c64.regions()),
  };
}

/** Rows of 16 bytes, with their characters. Goes on from 0000 after FFFF. */
function memory({ c64 }: Machine, start: number, length: number): Value {
  const rows: Value[] = [];
  for (let done = 0; done < length; done += ROW) {
    const bytes = Array.from({ length: Math.min(ROW, length - done) }, (_, index) =>
      c64.peek((start + done + index) % ALL),
    );
    rows.push({
      address: hex4((start + done) % ALL),
      bytes: bytes.map(hex2).join(" "),
      text: bytes.map((byte) => (byte >= 0x20 && byte <= 0x7e ? String.fromCharCode(byte) : ".")).join(""),
    });
  }
  return rows;
}

function instruction({ names }: Machine, line: Line): Value {
  const { address, label, bytes, text } = named(line, names);
  return {
    address: hex4(address),
    label,
    bytes: Array.from(bytes, hex2).join(" "),
    // As in the command line tool, a star marks the undocumented ones.
    code: line.undocumented ? `*${text}` : text,
  };
}
