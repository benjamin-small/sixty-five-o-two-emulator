import type { CommandCtx, CommandSpec, PosArg, Value } from "@benjamin-small/browser-terminal";
import type { BusCycle, FlagsState, Line } from "emu6502-wasm";
import { hex2, hex4, parseHex } from "./hex";
import { named } from "./listing";
import type { Machine, RegisterName, Stop } from "./machine.svelte";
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

const address: PosArg = { name: "address", shape: "str", desc: "A name, or hexadecimal without a $" };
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
          // Fewer than asked for, if it locked up.
          cycles.push(...machine.c64.recentCycles(machine.c64.cpu.cycles - before));
        }
        return cycles.map(({ cycle, address, value, is_write, purpose }) => ({
          cycle, address: hex4(address), value: hex2(value), does: is_write ? "write" : "read", purpose,
        }));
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
      optional: [address], completes: "address",
      run([at], { say }) {
        const { c64 } = machine;
        if (at === undefined) {
          const stops = [
            ...[...c64.breakpoints].map((address) => ({
              pauses: "at", address: hex4(address), name: machine.names.at(address),
              now: named(c64.disassemble(address, 1)[0], machine.names).text,
            })),
            ...machine.watches.map((address) => ({
              pauses: "when it changes", address: hex4(address), name: machine.names.at(address),
              now: hex2(c64.peek(address)),
            })),
          ];
          if (stops.length === 0) say("Nothing will pause it.");
          return stops;
        }
        const address = where(at);
        c64.breakpoints = [...new Set([...c64.breakpoints, address])].sort((one, other) => one - other);
        say(`Will pause at ${place(address)}.`);
        return [];
      },
    },
    {
      name: "watch", summary: "Pause when a byte changes, and say what changed it",
      required: [address], completes: "address",
      run([at], { say }) {
        const address = where(at);
        machine.watches = [...new Set([...machine.watches, address])].sort((one, other) => one - other);
        say(`Will pause when ${place(address)} changes from ${hex2(machine.c64.peek(address))}.`);
        return [];
      },
    },
    {
      name: "delete", summary: "Stop pausing for an address",
      required: [address], completes: "address",
      run([at], { say }) {
        const address = where(at);
        const others = (addresses: Iterable<number>) => [...addresses].filter((other) => other !== address);
        const { c64, watches } = machine;
        if (!watches.includes(address) && !c64.breakpoints.includes(address)) {
          throw new Error(`Nothing pauses at ${place(address)}. Type break to see what does.`);
        }
        c64.breakpoints = others(c64.breakpoints);
        machine.watches = others(watches);
        say(`Will no longer pause for ${place(address)}.`);
        return [];
      },
    },
  ];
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

/** Why the C64 paused by itself. */
export function describeStop(machine: Machine, stop: Stop): string {
  const { c64, names } = machine;
  const code = (address: number) => named(c64.disassemble(address, 1)[0], names).text;
  if (stop.reason === "breakpoint") return `Paused at ${describePlace(machine, stop.address)}: ${code(stop.address)}`;
  if (stop.reason === "jammed") {
    return `The processor locked up at ${describePlace(machine, stop.address)}. Use jump or reset to free it.`;
  }
  const what = `Paused: ${describePlace(machine, stop.watched)} changed from ${hex2(stop.from)} to ${hex2(stop.to)}`;
  if (stop.by === "interrupt") return `${what} by an interrupt starting.`;
  return stop.by === null
    ? `${what} by itself, not by an instruction.`
    : `${what} by ${code(stop.by)}, at ${describePlace(machine, stop.by)}.`;
}

/** `09AC (bank_pellets)`, or `09AF (in bank_pellets)` further on. */
function describePlace({ names, c64 }: Machine, address: number): string {
  const exact = names.at(address);
  if (exact) return `${hex4(address)} (${exact})`;
  const area = names.whereIs(address, c64.regions());
  return area ? `${hex4(address)} (in ${area})` : hex4(address);
}

function findAddress(machine: Machine, text: string): number {
  const found = machine.names.find(text) ?? parseHex(text, 4);
  if (found !== null) return found;
  const named = machine.names.all().length > 0;
  throw new Error(`'${text}' is not ${named ? "a name or " : ""}a hexadecimal address from 0000 to FFFF.`);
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
