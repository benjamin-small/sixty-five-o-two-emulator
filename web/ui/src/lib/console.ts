import { describeNow } from "emu6502-wasm";
import type { CommandCtx, CommandSpec, PosArg, Value } from "@benjamin-small/browser-terminal";
import type { BankWindow, Breakpoint, BusCycle, C64, ChipName, FlagsState, Line, Nes, Way } from "emu6502-wasm";
import { effects, plural, summarize } from "./ahead";
import {
  describeCondition, describeMaker, describePlace, describeRange, promise, readCondition, readRange, WHENS, type When,
} from "./breakpoints";
import { describeScreens, sizeInWords, viewsOf } from "./cartridge";
import { describe } from "./computers";
import { entryAt, heardAt, heldBy, ledTo, parseAddress, registerAt } from "./explain";
import { decimal, hex2, hex4, parseHex } from "./hex";
import { loadLibrary, theLibrary } from "./library.svelte";
import { named } from "./listing";
import type { Machine, RegisterName } from "./machine.svelte";
import { PC_NAMES, pcCommands } from "./console-pc";
import type { Shown } from "./panels";
import { describeFilter } from "./sid";
import type { Place } from "./names";
import { placeName } from "./notebook";
import type { Field } from "./page.svelte";
import { loadSource, offsetOf } from "./source";
import { describeSpeed } from "./speed";
import { describeVoices, describeWrites, writesOf } from "./sound-chip";
import { stackEntries } from "./stack";
import { DOES } from "./uses";
import { blocksOf, CYCLES, describeShowing, spritesNow, type Block } from "./video";

/** One of the console's commands. */
export interface Command extends CommandSpec {
  summary: string;
  /** A quicker way to type it. */
  short?: string;
  /** What the first word is, so that Tab can finish it. */
  completes?: "address" | "register" | "name" | "entry";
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
/** How many bus cycles a machine can look back on. */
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
const range: PosArg = { ...address, desc: "A name, hexadecimal without a $, or the first and last of several: 0200-02ff. For one bank of a cartridge: 3:8123" };
const condition: PosArg = { name: "condition", shape: "str", desc: "if, then a check in quotes: if 'x = 5'" };
/** What can happen to a byte. */
const BYTE_WHENS: When[] = ["read", "written", "changed"];
const count = (what: string): PosArg => ({ name: "count", shape: "str", desc: `How many ${what}, as an ordinary number` });

/** The commands for looking into a machine and changing it. */
export function commands(machine: Machine): Command[] {
  const where = (text: string) => findAddress(machine, text);
  const place = (at: number) => describePlace(machine, at);
  const [step, ...others] = moving(machine, { registers: () => registers(machine), where });

  return [
    // Moving
    step,
    {
      name: "tick", short: "t", summary: "Pause, then run one clock cycle or several, and list them",
      optional: [count("cycles")],
      run(words) {
        let left = readLength(words[0], 1);
        const cycles: BusCycle[] = [];
        machine.pause();
        while (left > 0 && !machine.lockedUp) {
          const before = machine.computer.cpu.cycles;
          const now = Math.min(left, CYCLES_REMEMBERED);
          machine.step("cycle", now);
          left -= now;
          // Fewer than asked for, if something stopped it.
          cycles.push(...machine.computer.recentCycles(machine.computer.cpu.cycles - before));
          if (machine.stop) break;
        }
        return cycles.map(({ cycle, address, value, is_write, purpose }) => ({
          cycle, address: hex4(address), value: hex2(value), does: is_write ? "write" : "read", purpose,
        }));
      },
    },
    ...others,
    {
      name: "jump", short: "j", summary: "Carry on from another address",
      required: [address], completes: "address",
      run([to]) {
        machine.changeRegister("pc", where(to));
        return registers(machine);
      },
    },
    {
      name: "reset", summary: "Press the computer's reset button. A C64 goes to its prompt, and an NES game starts over",
      run(_, { say }) {
        machine.pressReset();
        // The processor has yet to find out where to start.
        if (!machine.running) machine.step("instruction");
        if (machine.program && machine.is("c64")) say(`The page's Restart button brings back ${machine.title}.`);
        return registers(machine);
      },
    },

    // Looking
    {
      name: "regs", short: "r", summary: "Registers, flags and the next instruction",
      run: () => registers(machine),
    },
    {
      name: "next", short: "n", summary: "What the next instruction will do, before it does",
      run: (_, { say }) => machine.asItRuns(() => {
        const ahead = machine.computer.lookAhead();
        say(summarize(machine, ahead));
        const waits = ahead.cycles.filter(({ stalled }) => stalled).length;
        if (waits > 0) say(`It waits ${plural(waits, "cycle")} for another chip.`);
        const rows = effects(machine, ahead);
        if (rows.length === 0 && ahead.takes_branch === null && !machine.lockedUp) say("Nothing changes.");
        return rows;
      }),
    },
    {
      name: "explain", summary: "What an instruction, flag, register or word means, what is at an address, or the next instruction",
      rest: { name: "name", shape: "str", desc: "Such as lda, z, the stack, d011 or $0400. Tab finishes it" }, completes: "entry",
      run: (words, { say }) => explain(machine, words.join(" ") || undefined, say),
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
        const from = start === undefined ? machine.computer.currentInstruction() : where(start);
        return machine.computer.disassemble(from, readLength(length, 10)).map((line) => instruction(machine, line));
      },
    },
    {
      name: "source", summary: "Lines of source, around the one that made the next instruction or an address",
      optional: [address, count("lines, or 10")], completes: "address",
      run: ([at, length], { say }) =>
        sourceAround(machine, at === undefined ? machine.computer.currentInstruction() : where(at), readLength(length, 10), say),
    },
    {
      name: "uses", summary: "What calls a routine, jumps to an address, or reads or writes a variable",
      required: [range], completes: "address",
      run: ([at], { say }) => usesOf(machine, at, say),
    },
    {
      name: "blocks", summary: "How a routine branches: what always runs together, and where it can go next",
      optional: [address], completes: "address",
      run([at]) {
        if (at !== undefined) return blocksIn(machine, where(at));
        const { computer } = machine;
        const found = machine.asItRuns(() => blocksIn(machine, computer.currentInstruction()));
        // For what the page shows, which may be another bank.
        computer.findCode();
        return found;
      },
    },
    {
      name: "stack", summary: "What is on the stack, last thing pushed first",
      run(_, { say }) {
        const entries = stackEntries(machine.computer, machine.names, 256);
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
        const { calls } = machine.computer;
        if (calls.length === 0) say("Nothing called this.");
        return calls.reverse().map(({ from, to, kind }) => ({
          at: place(from),
          code: named(machine.computer.disassemble(from, 1)[0], machine.names).text,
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
        const all = machine.names.places();
        if (all.length === 0) say("This program came without names. Give one with: name 10f3 move_raider");
        return all
          .filter(({ name }) => name.toLowerCase().includes(text.toLowerCase()))
          .map(({ name, address: at, bank }) => {
            return { name, address: bank === null ? hex4(at) : `${bank}:${hex4(at)}`, kind: machine.names.inProgram(at) ? "program" : "variable" };
          });
      },
    },

    {
      name: "name", summary: "Name an address, take a name of yours away, or list all of yours",
      optional: [address, { name: "name", shape: "str", desc: "What to call it. Without one, this takes its name away" }], completes: "address",
      run([at, name = ""], { say }) {
        if (at === undefined) return yours(machine, "name", say);
        const spot = notedPlace(machine, at);
        const { name: old, comment } = machine.noteAt(spot);
        const place = placeName(spot);
        const given = machine.names.given(spot.address, spot.bank)?.name;
        if (!name && !old) throw new Error(given ? `${given} is the program's own name for ${place}, so it stays. Give it another one with: name ${given} better_name` : `${place} has no name.`);
        machine.write(spot, { name, comment });
        const now = machine.noteAt(spot).name || given;
        if (!name) say(`${place} is no longer called ${old}.${given ? ` It is ${given} again.` : ""}`);
        else say(`${place} is now called ${now}.${old && old !== now ? ` It was ${old}.` : ""}`);
        return [];
      },
    },
    {
      name: "note", summary: "Write a comment on an address, take it away, or list all of yours",
      optional: [address], rest: { name: "words", shape: "str", desc: "What to write. Without any, this takes the comment away" }, completes: "address",
      run([at, ...words], { say }) {
        if (at === undefined) return yours(machine, "comment", say);
        const spot = notedPlace(machine, at);
        const { name, comment: old } = machine.noteAt(spot);
        const place = placeName(spot);
        const comment = words.join(" ").trim();
        if (!comment && !old) throw new Error(`There is no comment at ${place}.`);
        machine.write(spot, { name, comment });
        if (!comment) say(`Took this away from ${place}: ${old}`);
        else say(`Wrote that at ${place}${old && old !== comment ? `, in place of: ${old}` : "."}`);
        return [];
      },
    },

    // Cartridges
    {
      name: "banks", summary: "NES only: which bank of each of the cartridge's chips is where",
      run(_, { say }) {
        const nes = cartridgeOf(machine);
        const row = (who: string, { start, size, chip, bank, fixed }: BankWindow) => {
          const count = Math.ceil(nes.chipSizes[chip] / size);
          return {
            seen_by: who.replace("The ", "").toLowerCase(),
            addresses: `${hex4(start)}-${hex4(start + size - 1)}`,
            chip: CHIPS[chip],
            bank: count > 1 ? `${bank} of 0-${count - 1}` : "all of it",
            always: fixed ? "yes" : "",
          };
        };
        say(`Its board is ${nes.boardName}. Its screens: ${describeScreens(nes).toLowerCase()}.`);
        return viewsOf(nes).flatMap(({ who, windows }) => windows.map((window) => row(who, window)));
      },
    },
    {
      name: "switches", summary: "NES only: the latest times the cartridge changed what is where, latest first",
      run(_, { say }) {
        const { switches } = cartridgeOf(machine);
        if (switches.length === 0) say("Nothing has been switched yet.");
        return switches.reverse().map(({ cycle, instruction, instruction_bank: bank, address, value, from, from_chip, window }) => ({
          cycle, at: hex4(window.start), chip: CHIPS[window.chip], size: sizeInWords(window.size),
          from: from_chip === window.chip ? from : `${CHIPS[from_chip]} ${from}`, to: window.bank, wrote: `${hex2(value)} to ${hex4(address)}`,
          by: machine.names.isShowing({ address: instruction, bank }) ? place(instruction) : `${bank}:${hex4(instruction)}`,
        }));
      },
    },
    {
      name: "voices", summary: "what each voice of the sound chip plays now",
      run(_, { say }) {
        if (!machine.nes) say(`Filter: ${describeFilter(machine.c64).words}`);
        return describeVoices(machine.computer).map(({ name, note, pitch, volume, level, words }) => ({
          voice: name, note, pitch, ...(level === undefined ? { volume: volume ?? "" } : { level }), doing: words,
        }));
      },
    },
    {
      name: "writes", summary: "the latest things the sound chip was told, and by what, latest first",
      run(_, { say }) {
        const orders = describeWrites(writesOf(machine.computer));
        if (orders.length === 0) say("Nothing has been written to it yet.");
        return orders.map(({ write, words }) => ({
          cycle: write.cycle, address: hex4(write.address), value: hex2(write.value), told: words, by: describeMaker(machine, write),
        }));
      },
    },

    // The C64's video chip
    {
      name: "line", summary: "C64 only: what the video chip did on each cycle of a line, and when the processor waited",
      run(_, { say }) {
        const { vic } = videoOf(machine);
        const after = vic.cycle < CYCLES ? ` Cycles after ${vic.cycle} are from the line before.` : "";
        say(`Line ${vic.line}, cycle ${vic.cycle} of ${CYCLES}.${after}`);
        const { first, second, processor } = blocksOf(vic);
        const starts = new Set([...first, ...second, ...processor].map(({ from }) => from));
        const from = [...starts].sort((a, b) => a - b);
        const at = (blocks: Block[], cycle: number) => {
          const { kind, label } = blocks.findLast((block) => block.from <= cycle)!;
          return kind === "sprite" ? `sprite ${label}` : kind === "refresh" ? "refresh" : label;
        };
        return from.map((cycle, index) => {
          const last = (from[index + 1] ?? CYCLES + 1) - 1;
          return {
            cycles: last > cycle ? `${cycle}-${last}` : `${cycle}`,
            first_half: at(first, cycle), second_half: at(second, cycle), processor: at(processor, cycle),
          };
        });
      },
    },
    {
      name: "sprites", summary: "C64 only: each time a sprite is shown in the picture, and where",
      run(_, { say }) {
        const c64 = videoOf(machine);
        const shown = spritesNow(c64);
        if (shown.length === 0) say("There are no sprites in the picture.");
        return shown.map((it) => {
          const { colors, size, touched } = Object.fromEntries(
            describeShowing(it).map(({ name, text }) => [name.toLowerCase(), text]),
          );
          return {
            sprite: it.number, x: it.x, y: it.line & 0xff, size: size.replace(" dots", ""), colors,
            order: it.behind ? "behind" : "in front", touched: touched.toLowerCase(), shape: hex4(it.address),
          };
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
        const { computer, breakpoints, names } = machine;
        if (breakpoints.length === 0) say("Nothing will pause it.");
        return breakpoints.map((it) => ({
          pauses: it.when === "run" ? "at" : WHENS[it.when],
          address: it.first === it.last ? `${it.bank === null ? "" : `${it.bank}:`}${hex4(it.first)}` : describeRange(names, it),
          name: names.at(it.first, it.bank),
          now: contents(machine, it),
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

interface Moving {
  /** What to show once it is there. */
  registers(): Value;
  where(text: string): number;
}

/** The commands that run any computer for a while. */
export function moving(machine: Shown, { registers, where }: Moving): Command[] {
  return [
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
        return registers();
      },
    },
    {
      name: "frame", summary: "Pause, then finish the picture, or several",
      optional: [count("pictures")],
      async run(words, { signal }) {
        machine.pause();
        for (let left = readCount(words[0], 1); left > 0 && !machine.lockedUp && !signal.aborted; left--) {
          machine.step("frame");
          if (machine.stop) break;
          if (left > 1) await new Promise((next) => setTimeout(next));
        }
        return registers();
      },
    },
    {
      name: "over", short: "o", summary: "Run one instruction, or a whole routine if it calls one",
      run(_, { say }) {
        machine.stepOver();
        return arrived(machine, registers, say);
      },
    },
    {
      name: "out", summary: "Run until this routine returns",
      run(_, { say }) {
        if (!machine.stepOut()) throw new Error(NO_CALLER);
        return arrived(machine, registers, say);
      },
    },
    {
      name: "until", short: "u", summary: "Run to an address, or once around to it from there",
      required: [address], completes: "address",
      run([to], { say }) {
        machine.runTo(where(to));
        return arrived(machine, registers, say);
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
        return registers();
      },
    },
    {
      name: "continue", short: "c", summary: "Carry on. The prompt comes straight back",
      run(_, { say }) {
        if (machine.lockedUp) throw new Error(machine.panels.stuck);
        if (machine.running) say("It is already running.");
        else machine.resume();
        return [];
      },
    },
    {
      name: "pause", summary: "Pause",
      run() {
        machine.pause();
        return registers();
      },
    },
    {
      name: "speed", summary: "Choose how fast it runs, as the page's Speed does, or say how fast that is",
      optional: [{ name: "speed", shape: "str", desc: "Clock cycles a second, as an ordinary number, or real" }],
      run([text], { say }) {
        if (text !== undefined) machine.speed = readSpeed(text, machine.realTime);
        const isReal = machine.speed >= machine.realTime;
        say(isReal ? "It runs as fast as a real one." : `It runs at ${describeSpeed(machine.speed, machine.realTime)}.`);
        return [];
      },
    },
  ];
}

/** Where a step ended, or what it is still waiting for. */
function arrived(machine: Shown, registers: () => Value, say: Context["say"]): Value {
  if (!machine.goal) return registers();
  say(`${machine.panels.why()} Type pause to give up.`);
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
  const now = when === "changed" && place.first === place.last ? ` from ${hex2(machine.computer.peek(place.first))}` : "";
  const only = condition ? `, if ${describeCondition(machine.names, condition)}` : "";
  say(`${promise(machine, { ...place, when })}${now}${only}.`);
}

/** The instruction or byte a breakpoint is about, as it is now. */
function contents({ computer, names }: Machine, { first, bank, when }: Breakpoint): string {
  if (!names.isShowing({ address: first, bank })) return "in another bank";
  return when === "run" ? named(computer.disassemble(first, 1)[0], names).text : hex2(computer.peek(first));
}

/** Change or remove every breakpoint at a place. Returns the place, in words. */
function change(machine: Machine, at: string, act: (it: Breakpoint) => Breakpoint | null): string {
  const range = readRange(machine.names, at);
  const { first, last, bank = null } = range;
  // Without a bank, it is about those in any.
  const isHere = (it: Breakpoint) => it.first === first && it.last === last && (bank === null || it.bank === bank);
  const isShown = first === last && machine.names.isShowing({ address: first, bank });
  const place = isShown ? describePlace(machine, first) : describeRange(machine.names, range);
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

/** Give the console the commands for a computer, under their short names too. Returns all of those. */
export function register(terminal: Terminal, machine: Shown): string[] {
  const names: string[] = [];
  for (const { run, short, completes, ...spec } of commandsOf(machine)) {
    const act = (args: { positionals: Value[] }, _: Value, { log, signal }: Pick<CommandCtx, "log" | "signal">) =>
      run(args.positionals.map(String), { say: log, signal });
    terminal.registerCommand(spec, act);
    if (short) terminal.registerCommand({ ...spec, name: short, summary: `Short for ${spec.name}` }, act);
    names.push(spec.name, ...(short ? [short] : []));
  }
  return names;
}

/** The commands for whatever is on. */
export const commandsOf = (machine: Shown) => (machine.kind === "pc" ? pcCommands(machine) : commands(machine));

/** What Tab could finish a word with. */
export function complete(machine: Shown, command: string, wordsBefore: number): string[] {
  if (wordsBefore > 0) return [];
  const found = commandsOf(machine).find(({ name, short }) => name === command || short === command);
  if (machine.kind === "pc") return found?.completes === "register" ? PC_NAMES : [];
  if (found?.completes === "register") return [...REGISTERS, ...Object.keys(FLAGS), ...LINES];
  if (found?.completes === "entry") return (theLibrary()?.entries ?? []).map(({ id }) => id);
  return found?.completes ? machine.names.all() : [];
}

/** Commands worth trying in what is running now. */
export function suggestions(machine: Shown): string {
  if (machine.kind === "pc") return "Try: requests       mem ds:0000       break dos 3d";
  const examples = machine.program?.suggestions ?? describe(machine.computer).suggestions;
  return `Try: ${[...examples, "hot | head 5"].join("       ")}`;
}

/** What to say when the console first opens. */
export function greeting(machine: Shown): string {
  if (machine.kind === "pc") {
    return [
      `This is the PC on the page. ${suggestions(machine)}`,
      "Addresses are hexadecimal: 0742:0100, ds:0080 or $7520. Type help for more, or Escape to leave.",
    ].join("\n");
  }
  return [
    `This is the ${describe(machine.computer).name} on the page. ${suggestions(machine)}`,
    "Addresses are hexadecimal, without a $: d020, not $d020. Tab finishes names. Type help for more, or Escape to leave.",
  ].join("\n");
}

function findAddress(machine: Machine, text: string): number {
  const { first, last, bank = null } = readRange(machine.names, text);
  if (first !== last) throw new Error("That works for one address at a time.");
  if (!machine.names.isShowing({ address: first, bank })) {
    throw new Error(`${text.trim()} is in bank ${bank}, but bank ${machine.computer.bankAt(first)} is at ${hex4(first)} now.`);
  }
  return first;
}

/** An address to name or write about. Where banks can switch, it is in the one that shows, unless it says another. */
function notedPlace(machine: Machine, text: string): Place {
  const { first, last, bank = null } = readRange(machine.names, text);
  if (first !== last) throw new Error("That is about one address.");
  return { address: first, bank: bank ?? machine.bankAt(first) };
}

/** What someone named or wrote themselves. */
function yours(machine: Machine, field: Field, say: (line: string) => void): Value[] {
  const found = machine.notes.filter((it) => it[field]);
  if (found.length === 0) say(field === "name" ? "You haven't named anything yet. Do it with: name 10f3 move_raider" : "There are no comments yet. Write one with: note 10f3 moves the raider");
  return found.map((it) => ({ address: placeName(it), name: it.name || machine.names.at(it.address, it.bank ?? null), comment: it.comment }));
}

const CHIPS: Record<ChipName, string> = {
  ProgramRom: "program ROM", ProgramRam: "program RAM", PictureRom: "picture ROM", PictureRam: "picture RAM",
};

function cartridgeOf({ nes }: Machine): Nes {
  if (!nes) throw new Error("A C64 is running. This is about the cartridge in an NES.");
  return nes;
}

function videoOf(machine: Machine): C64 {
  if (!machine.is("c64")) throw new Error("An NES is running. This is about the C64's video chip.");
  return machine.c64;
}

export function readByte(text: string): number {
  const value = parseHex(text, 2);
  if (value === null) throw new Error(`'${text}' is not a hexadecimal byte from 00 to FF.`);
  return value;
}

export function readCount(text: string | undefined, usual: number): number {
  if (text === undefined) return usual;
  if (!/^\d+$/.test(text)) throw new Error(`'${text}' is not a count, such as 10.`);
  return Number(text);
}

/** A speed in cycles a second. Nothing here runs faster than a real one. */
function readSpeed(text: string, realTime: number): number {
  const speed = text === "real" ? realTime : /^\d+$/.test(text) ? Number(text) : 0;
  if (speed === 0) throw new Error(`'${text}' is not a speed. Use cycles a second, such as 20000, or real.`);
  return Math.min(speed, realTime);
}

export function readLength(text: string | undefined, usual: number): number {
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
  else machine.computer.change({ cpu: { [line!]: value === "1" } });
}

/** The registers, and what the processor will do next. */
function registers({ computer, names }: Machine): Value {
  const { cpu } = computer;
  const next = computer.nextInstruction();
  const at = computer.currentInstruction();
  let doing: string;
  if (cpu.current.stage === "Jammed") doing = "locked up";
  else if (cpu.current.servicing) doing = `service ${cpu.current.servicing} interrupt`;
  else if (next === undefined) doing = `partway through ${cpu.current.opcode.mnemonic}`;
  else doing = named(computer.disassemble(next, 1)[0], names).text;
  return {
    a: hex2(cpu.a),
    x: hex2(cpu.x),
    y: hex2(cpu.y),
    sp: hex2(cpu.sp),
    pc: hex4(cpu.pc),
    flags: Object.entries(FLAGS).map(([letter, flag]) => (cpu.flags[flag] ? letter.toUpperCase() : "-")).join(""),
    next: doing,
    where: names.whereIs(at, computer.regions()),
  };
}

/** Rows of 16 bytes, with their characters. Goes on from 0000 after FFFF. */
function memory({ computer }: Machine, start: number, length: number): Value {
  const rows: Value[] = [];
  for (let done = 0; done < length; done += ROW) {
    const bytes = Array.from({ length: Math.min(ROW, length - done) }, (_, index) =>
      computer.peek((start + done + index) % ALL),
    );
    rows.push({
      address: hex4((start + done) % ALL),
      bytes: bytes.map(hex2).join(" "),
      text: bytes.map((byte) => (byte >= 0x20 && byte <= 0x7e ? String.fromCharCode(byte) : ".")).join(""),
    });
  }
  return rows;
}

/** The instructions that name something, or any of its bytes. */
function usesOf({ computer, names }: Machine, text: string, say: Context["say"]): Value {
  const range = readRange(names, text);
  const { first, bank = null } = range;
  if (!names.isShowing({ address: first, bank })) throw new Error(`${describeRange(names, range)} isn't in view. Type banks to see what is.`);
  const last = first === range.last ? first + names.extent(first) - 1 : range.last;
  computer.findCode();
  const uses = computer.uses(first, last);
  const place = describeRange(names, { ...range, bank: null });
  if (uses.length === 0) say(`Nothing that was found names ${place}. To catch a use through a pointer: break ${text.trim()} read`);
  return uses.map(({ by, kind }) => {
    const line = computer.disassemble(by, 1)[0];
    return { does: DOES[kind], ...instructionRow(names, line), label: names.offset(by) };
  });
}

/** When each way is taken. Only one of a branch's two may be there, if the other leads to data. */
const WHEN: Record<Way["kind"], string> = { taken: " if it jumps", notTaken: " if it doesn't jump", jump: "", on: "" };

/** Each instruction of the routine that an address is in, with the block it is in and where the last of each goes. */
function blocksIn({ computer, names }: Machine, address: number): Value {
  computer.findCode();
  const place = ({ to, leaves }: Way) => `${leaves ? "leaves for " : ""}${names.offset(to) || hex4(to)}`;
  return computer.blocks(computer.routineAt(address)).flatMap(({ lines, ways: [way, other] }, index) =>
    lines.map((line) => {
      const then = !way || line !== lines.at(-1) ? "" : other ? `${place(way)}${WHEN[way.kind]}, or else ${place(other)}` : place(way) + WHEN[way.kind];
      return { block: index + 1, ...instructionRow(names, line), then };
    }),
  );
}

/** Say all there is to say about something, as `emu6502 explain` does, and how it is now. */
async function explain(machine: Machine, name: string | undefined, say: Context["say"]): Promise<Value> {
  const { facts } = await loadLibrary();
  const { computer } = machine;
  // Even while someone looks at another bank.
  const opcode = machine.asItRuns(() => computer.peek(computer.currentInstruction()));
  const now: string[] = [];
  let entry = name === undefined ? facts.forOpcode(opcode).instruction : facts.entry(name);
  const at = name === undefined ? null : addressOf(machine, name, entry !== null);
  machine.asItRuns(() => {
    if (at !== null) {
      entry = entryAt(machine, at)!;
      const { value, bits, told, canRead } = registerAt(machine, at, entry.bits);
      now.push(canRead ? `reading ${hex4(at)} gives ${decimal(value)}.` : `${hex4(at)} was set to ${decimal(value)}.`);
      now.push(...facts.describeValue(entry.id, bits), ...setTo(told), ...ledTo(machine, at).map(sentence));
      const heard = heardAt(machine, at);
      if (heard) now.push(`A store there is for the ${machine.nes!.boardName}: explain ${heard.id}.`);
    } else if (name !== undefined && entry) {
      const says = describeNow(entry.id, computer.cpu);
      if (says !== null) now.push(`${says}.`);
      const held = heldBy(machine, entry);
      if (held.length === 1) now.push(`it holds ${decimal(held[0].value)}.`, ...facts.describeValue(entry.id, held[0].bits), ...setTo(held[0].told), ...ledTo(machine, held[0].address).map(sentence));
      else now.push(...held.map(({ address, value, told }) => `${hex4(address)} holds ${decimal(value)}${told === null ? "" : `, and was set to ${decimal(told)}`}.`));
    }
  });
  // This says what is close to a name that nothing has.
  const lines = facts.describe(entry?.id ?? name!);
  if (now.length > 0) lines.push("", `Right now: ${now[0]}`, ...now.slice(1));
  lines.forEach(say);
  return [];
}

/** Words that began a line, to go on inside a sentence. Names such as DOS and INT keep their letters. */
export const sentenceOf = (words: string) => (/^[A-Z][a-z]/.test(words) ? words[0].toLowerCase() + words.slice(1) : words);

const sentence = (words: string) => `${words}.`;

/** What a register was last told, if that isn't what it says. */
const setTo = (told: number | null) => (told === null ? [] : [`It was set to ${decimal(told)}.`]);

/**
 * The address that someone means, if they do: `$D011`, or four digits. A name in the program counts too, unless it
 * is one in the entries.
 */
function addressOf({ names }: Machine, text: string, isEntry: boolean): number | null {
  return parseAddress(text) ?? (isEntry ? null : names.find(text));
}

/** Lines of source around the one that made what is at an address, with a mark at that one. */
async function sourceAround(machine: Machine, at: number, count: number, say: Context["say"]): Promise<Value> {
  const { program, computer, names } = machine;
  if (!program) throw new Error("There is only source for the page's own programs.");
  // It may have moved on by the time that comes.
  const offset = offsetOf(machine, at);
  const size = computer.disassemble(at, 1)[0].bytes.length;
  const now = computer.peekRange(at, size);
  const source = await loadSource(program.id);
  const place = offset === null ? null : source.lineAt(offset);
  if (!place) throw new Error(`None of its source is at ${describePlace(machine, at)}.`);
  const { path, lines } = source.files[place.file];
  say(path);
  const made = names.program.slice(offset!, offset! + size);
  if (machine.program === program && made.some((byte, index) => byte !== now[index])) {
    const list = (bytes: Uint8Array) => Array.from(bytes, hex2).join(" ");
    say(`Memory has changed since. This line made ${list(made)} at ${hex4(at)}, and now it is ${list(now)}.`);
  }
  const first = Math.max(0, place.line - 1 - Math.floor(count / 3));
  return lines.slice(first, first + count).map((text, index) => {
    const line = first + index + 1;
    return { line, here: line === place.line ? ">" : "", source: text };
  });
}

const instruction = ({ names }: Machine, line: Line): Value => instructionRow(names, line);

function instructionRow(names: Machine["names"], line: Line) {
  const { address, label, bytes, text } = named(line, names);
  const comment: Record<string, string> = names.hasComments ? { comment: names.comment(address) } : {};
  return {
    address: hex4(address),
    label,
    bytes: Array.from(bytes, hex2).join(" "),
    // As in the command line tool, a star marks the undocumented ones.
    code: line.undocumented ? `*${text}` : text,
    ...comment,
  };
}
