import { describeCycle, describeNext, FLAG_LETTERS } from "./ahead";
import {
  describeGoal, describePlace, describeRange, describeStop, describeWhen, readCondition, readRange, stopsAt, WHENS, type When,
} from "./breakpoints";
import { describeChips } from "./chips";
import { explain, type Subject } from "./explain";
import { hex2, hex4 } from "./hex";
import { arrowsFor, characterOf, colored, describeItem, Layout, layOut, noteFor, targetOf, type Row } from "./listing";
import type { Machine, RegisterName } from "./machine.svelte";
import { type Addresses, type Listing, type Panels, reading } from "./panels";
import { stackEntries } from "./stack";
import { howItGotHere, lastInstructions } from "./trail";

/** What a screen reader calls the flags. */
const FLAG_NAMES: Record<string, string> = {
  N: "Negative", V: "Overflow", D: "Decimal", I: "Interrupts off", Z: "Zero", C: "Carry",
};
/** The stack is never larger. */
const STACK = 0x100;
/** Brighter than this counts as just used. */
const LIT = 0.3;

/** What a C64 or an NES has to say in the panels. */
export class Panels6502 implements Panels {
  #machine: Machine;
  readonly addresses: Addresses;
  readonly hasCycles = true;
  readonly whens = WHENS;
  readonly examples = { place: "Name or address", condition: "x = 5" };

  constructor(machine: Machine) {
    this.#machine = machine;
    this.addresses = {
      size: 0x10000,
      width: 4,
      hint: "Name or address",
      get rule() {
        return `Type an address from 0 to FFFF${machine.program ? `, or one of ${machine.title}'s names such as start` : ""}.`;
      },
      write: hex4,
      writeCode: hex4,
      writeStack: hex4,
      read: (text) => readRange(machine.names, text),
    };
  }

  registers() {
    const { look: { cpu, before }, names } = this.#machine;
    const shown = (id: RegisterName, digits: number, note: string) => ({
      id, name: id.toUpperCase(), value: cpu[id], digits, quiet: 0, note, changed: before !== null && before[id] !== cpu[id],
    });
    return [
      shown("a", 2, `${cpu.a}`),
      shown("x", 2, `${cpu.x}`),
      shown("y", 2, `${cpu.y}`),
      shown("sp", 2, `next free at 01${hex2(cpu.sp)}`),
      shown("pc", 4, names.offset(cpu.pc)),
    ];
  }

  flags() {
    const { cpu: { flags }, before } = this.#machine.look;
    return FLAG_LETTERS.map(([letter, flag]) => ({
      id: flag, letter, name: FLAG_NAMES[letter], on: flags[flag], changed: before !== null && before.flags[flag] !== flags[flag],
    }));
  }

  setRegister(id: string, value: number) {
    this.#machine.setRegister(id as RegisterName, value);
  }

  flipFlag(id: string) {
    this.#machine.flipFlag(id as (typeof FLAG_LETTERS)[number][1]);
  }

  next() {
    return describeNext(this.#machine);
  }

  lastCycle() {
    const { last } = this.#machine.look;
    return last ? describeCycle(this.#machine, last) : null;
  }

  ran(count: number) {
    return lastInstructions(this.#machine, count);
  }

  calls() {
    return howItGotHere(this.#machine);
  }

  /** One for each byte, or for both bytes of a return address. */
  stack() {
    const { computer, names } = this.#machine;
    const bytes = stackEntries(computer, names, STACK);
    const rows = bytes.flatMap(({ address, value, returnsTo, isFlags }, index) => {
      if (bytes[index - 1]?.returnsTo) return [];
      return {
        address,
        values: (returnsTo ? [value, bytes[index + 1].value] : [value]).map(hex2).join(" "),
        returnsTo: returnsTo && { address: returnsTo.address, name: names.offset(returnsTo.address) || hex4(returnsTo.address) },
        note: isFlags ? "the flags from before the interrupt" : "",
        about: isFlags ? "register/p" : undefined,
      };
    });
    const size = STACK - 1 - computer.cpu.sp;
    return { rows, size: `${size} ${size === 1 ? "byte" : "bytes"}` };
  }

  describePlace(address: number) {
    return describePlace(this.#machine, address);
  }

  describeByte(address: number) {
    const { names, computer } = this.#machine;
    const name = names.at(address);
    const where = names.whereIs(address, computer.regions());
    const comment = names.comment(address);
    return `${name && name !== where ? `${name}, in ${where}` : where}${comment ? ` ; ${comment}` : ""}`;
  }

  why() {
    const { stop, goal } = this.#machine;
    if (goal) return describeGoal(this.#machine, goal);
    // There is a notice about locking up.
    return stop && stop.reason !== "jammed" ? describeStop(this.#machine, stop) : "";
  }

  stopped() {
    const { stop } = this.#machine;
    return stop ? describeStop(this.#machine, stop) : "";
  }

  readonly stuck = "The processor has locked up. Use jump or reset to free it.";

  drawing() {
    const { nes } = this.#machine;
    if (nes) return `Beam: line ${nes.ppu.line}, dot ${nes.ppu.dot}`;
    const { line, cycle } = this.#machine.c64.vic;
    return `Beam: line ${line}, cycle ${cycle}`;
  }

  time() {
    return `${this.#machine.computer.cpu.cycles.toLocaleString("en")} cycles`;
  }

  get moment() {
    return this.#machine.look.cpu.cycles;
  }

  layOut(last: Listing | undefined) {
    return layOut(this.#machine.computer, this.#machine.names, last instanceof Layout ? last : undefined);
  }

  row(listing: Listing, row: number) {
    return (listing as Layout).read(this.#machine.computer, row);
  }

  writeRow(_: Listing, address: number) {
    return hex4(address);
  }

  noteFor(listing: Listing, row: Row, before: Row | null) {
    return noteFor(row, before, this.#machine.computer, listing as Layout);
  }

  exactly() {
    const { lookingAt, computer, names } = this.#machine;
    return lookingAt === null ? describeItem(computer, names) : "";
  }

  arrows(listing: Listing, rows: Row[], first: number) {
    return arrowsFor(rows, first, listing);
  }

  colored = colored;

  targetOf(address: number) {
    const target = targetOf(this.#machine.computer.disassemble(address, 1)[0]);
    return target === null ? null : { address: target, segment: null };
  }

  whyNoCode() {
    return "";
  }

  ranLately(address: number) {
    return this.#machine.heat.fetches[address];
  }

  visit() {}

  get firstByte() {
    return this.#machine.nes ? 0x0000 : 0x0400;
  }

  characterOf(byte: number) {
    return characterOf(this.#machine.computer)(byte);
  }

  useOf(address: number) {
    const { heat } = this.#machine;
    return heat.fetches[address] > LIT ? "ran" : heat.writes[address] > LIT ? "written" : heat.reads[address] > LIT ? "read" : "";
  }

  breakpoints() {
    const { breakpoints, names } = this.#machine;
    return breakpoints.map((it) => ({
      name: describeRange(names, it),
      when: describeWhen(names, it),
      enabled: it.enabled,
      hits: it.hits,
      place: { address: it.first, bank: it.bank, isCode: it.when === "run" },
    }));
  }

  turnBreakpoint(index: number, enabled: boolean) {
    const all = this.#machine.breakpoints;
    this.#machine.breakpoints = all.with(index, { ...all[index], enabled });
  }

  removeBreakpoint(index: number) {
    this.#machine.breakpoints = this.#machine.breakpoints.toSpliced(index, 1);
  }

  addBreakpoint(place: string, when: When, condition: string) {
    const range = reading("place", () => this.addresses.read(place));
    const only = condition.trim() ? reading("condition", () => readCondition(this.#machine, condition)) : null;
    this.#machine.addBreakpoint({ ...range, when, condition: only });
  }

  stopsAt(first: number, last = first) {
    return stopsAt(this.#machine, first, last);
  }

  chips() {
    return describeChips(this.#machine.computer);
  }

  explain(subject: Subject) {
    return explain(this.#machine, subject);
  }
}
