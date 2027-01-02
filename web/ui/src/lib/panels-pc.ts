import type { Breakpoint, Condition, Region } from "emu6502-wasm-pc";
import { stopsOf, type Range, type When } from "./breakpoints";
import { explainPlainly, type Subject } from "./explain";
import { hex2, hex4 } from "./hex";
import { arrowsFor, type Row } from "./listing";
import { type Addresses, type CodePlace, type Listing, type Panels, type RanRow, reading, type StackRow } from "./panels";
import { type PcListing, layOutPc } from "./pc-listing";
import {
  asking, coloredPc, describeAsked, describeNextPc, describePcChips, hex8, isPcJump, notePc, PC_FLAGS, SEGMENTS, WIDE,
} from "./pc-words";
import type { PcMachine } from "./pc.svelte";

const MEMORY = 0x80_0000;
const SEGMENT = 0x10000;
/** An address in front of which there is no room for a segment of its own. */
const MEGABYTE = 0x10_0000;
/** The last address that a segment reaches. */
const LAST_CODE = 0xffff * 16 + 0xffff;
/** How many places that someone went to are remembered, as an instruction starts there. */
const MOST_VISITS = 32;
/** How many instructions that ran tell where others start. The library keeps no more. */
const RAN = 64;
/** How many words of the stack to show. There is no telling where it ends. */
const WORDS = 64;

const WHENS = { run: "before it runs", read: "when it is read", written: "when it is written", changed: "when it changes" };
const RULE = "Type an address such as 0742:0100, ds:0080 or $7520.";

/** What is explained that is as true of a PC. */
const EXPLAINED = new Set(
  [
    "run", "restart", "back", "instruction", "over", "out", "frame", "explain", "keys", "program", "views", "console", "panes",
    "follow", "run-to", "breakpoint", "watch", "condition", "calls", "return", "next", "ran", "requests", "files",
  ].map((id) => `debugger/${id}`),
);

/** A breakpoint for what a program asks for, as someone types it: `dos 3d`, or `int 10`. */
const ASKED = /^\s*(dos|int)(?:\s+([0-9a-f]{1,2}))?(?:\s+([0-9a-f]{1,2}))?\s*$/i;

/** What a PC has to say in the panels. */
export class PcPanels implements Panels {
  #machine: PcMachine;
  /** Places in code that people went to, latest first. */
  #visits: { address: number; segment: number }[] = [];
  /** What people typed for memory, latest first. They expect to see those segments again. */
  #typed: { address: number; segment: number }[] = [];
  readonly addresses: Addresses;
  readonly hasCycles = false;
  readonly whens = WHENS;
  readonly examples = { place: "Address, or dos 3d", condition: "ax = 5" };

  constructor(machine: PcMachine) {
    this.#machine = machine;
    this.addresses = {
      size: MEMORY,
      width: 9,
      hint: "Address",
      rule: RULE,
      write: (address) => this.#write(address),
      writeCode: (address) => (address > LAST_CODE ? this.#write(address) : written(this.segmentOf(address), address)),
      writeStack: (address) => {
        const { selector } = machine.look.cpu.segments.ss;
        return reaches(selector, address) ? written(selector, address) : this.#write(address);
      },
      read: (text) => this.#read(text),
    };
  }

  // Addresses

  get #areas(): Region[] {
    return this.#machine.look.areas;
  }

  areaOf(address: number): Region | undefined {
    return this.#areas.find(({ start, end }) => start <= address && address <= end);
  }

  /** With the segment that someone typed for it, or else from the start of its area. */
  #write(address: number): string {
    if (address >= MEGABYTE) return `$${address.toString(16).toUpperCase()}`;
    const area = this.areaOf(address);
    // A program's own segments start before the area that it is in.
    const { segments } = this.#machine.look.cpu;
    const isHeld = (segment: number) => segment > 0 && SEGMENTS.some((name) => segments[name].selector === segment);
    const typed =
      this.#typed.find((it) => it.address === address) ??
      this.#typed.find(({ segment }) => reaches(segment, address) && (this.areaOf(segment * 16) === area || isHeld(segment)));
    if (typed) return written(typed.segment, address);
    const start = (area?.start ?? 0) >> 4;
    return written(start + Math.floor((address - start * 16) / SEGMENT) * (SEGMENT >> 4), address);
  }

  /** An address that an instruction uses, from the nearest segment that the program has in a register. */
  #name(address: number): string {
    const { segments } = this.#machine.look.cpu;
    const near = SEGMENTS.map((name) => segments[name].selector).filter((selector) => selector > 0 && reaches(selector, address));
    return near.length > 0 ? written(Math.max(...near), address) : this.#write(address);
  }

  #codeAt: unknown = null;
  #lastCode: { ran: Map<number, number>; segments: number[] } = { ran: new Map(), segments: [] };
  /** Where code is known to have run, and in which segments. */
  get #code() {
    const { look, computer } = this.#machine;
    if (this.#codeAt !== look) {
      this.#codeAt = look;
      const calls = computer.calls.flatMap((it): [number, number][] => [
        [it.from, it.from_segment], [it.to, it.to_segment], [it.back, it.back_segment],
      ]);
      const ran = new Map([...calls, ...computer.recentInstructions(RAN).map(({ address, segment }): [number, number] => [address, segment])]);
      ran.set(look.at, look.cpu.segments.cs.selector);
      this.#lastCode = { ran, segments: [...new Set(ran.values())] };
    }
    return this.#lastCode;
  }

  /** The segment that code at an address most likely runs in. */
  segmentOf(address: number): number {
    const { ran, segments } = this.#code;
    const exact = this.#visits.find((visit) => visit.address === address)?.segment ?? ran.get(address);
    if (exact !== undefined) return exact;
    const { selector } = this.#machine.look.cpu.segments.cs;
    const known = [selector, ...this.#visits.map(({ segment }) => segment), ...segments];
    return known.find((segment) => reaches(segment, address)) ?? Math.min(address >> 4, 0xffff);
  }

  #readOne(text: string): { address: number; segment: number | null } | null {
    const number = (digits: string, most: number) => (new RegExp(`^[0-9a-f]{1,${most}}$`, "i").test(digits) ? parseInt(digits, 16) : null);
    const [start, offset, ...more] = text.trim().split(":");
    if (more.length > 0) return null;
    if (offset === undefined) {
      const address = start.startsWith("$") ? number(start.slice(1), 8) : null;
      return address === null ? null : { address, segment: null };
    }
    const register = SEGMENTS.find((name) => name === start.toLowerCase());
    const segment = register ? this.#machine.look.cpu.segments[register].selector : number(start, 4);
    const far = number(offset, 4);
    return segment === null || far === null ? null : { address: segment * 16 + far, segment };
  }

  #read(text: string): Range {
    const [start, end, ...more] = text.split("-");
    const first = this.#readOne(start);
    const wrong = new Error(`'${text.trim()}' is not an address. ${RULE}`);
    if (!first || more.length > 0) throw wrong;
    // The end counts from the same segment.
    const short = end !== undefined && !end.includes(":") && !end.trim().startsWith("$");
    const last = end === undefined ? first : this.#readOne(short ? `${first.segment === null ? "$" : `${start.split(":")[0]}:`}${end.trim()}` : end);
    if (!last) throw wrong;
    if (Math.max(first.address, last.address) >= MEMORY) throw new Error(`'${text.trim()}' is past the end of memory, at $${(MEMORY - 1).toString(16).toUpperCase()}.`);
    if (first.address > last.address) throw new Error(`${text.trim()} ends before it starts.`);
    if (first.segment !== null) {
      const { address, segment } = first;
      this.#typed = [{ address, segment }, ...this.#typed.filter((it) => it.address !== address)].slice(0, MOST_VISITS);
      this.remember(first.address, first.segment);
    }
    return { first: first.address, last: last.address };
  }

  /** Someone typed or went to a place, so if that turns out to be code, it starts there in this segment. */
  remember(address: number, segment: number): void {
    this.#visits = [{ address, segment }, ...this.#visits.filter((visit) => visit.address !== address)].slice(0, MOST_VISITS);
  }

  visit(address: number, segment: number | null): void {
    this.remember(address, segment ?? this.segmentOf(address));
  }

  whyNoCode(address: number): string {
    return address > LAST_CODE ? `No program for 16 bits can run there. Memory shows what is at ${this.#write(address)}.` : "";
  }

  /** Another program runs. One that starts again is at the same place. */
  forget(): void {
    this.#visits = [];
    this.#typed = [];
  }

  // The processor

  registers() {
    const { cpu, before } = this.#machine.look;
    const wide = WIDE.map((id) => ({
      id, name: id.toUpperCase(), value: cpu[id], digits: 8,
      // A 16-bit program only uses the lower half.
      quiet: cpu[id] >>> 16 === 0 ? 4 : 0,
      note: "", changed: before !== null && before[id] !== cpu[id],
    }));
    const segments = SEGMENTS.map((id) => {
      const { selector } = cpu.segments[id];
      return {
        id, name: id.toUpperCase(), value: selector, digits: 4, quiet: 0, note: "",
        changed: before !== null && before.segments[id].selector !== selector,
      };
    });
    const ip = { id: "ip", name: "IP", value: cpu.eip & 0xffff, digits: 4, quiet: 0, note: "", changed: before !== null && before.eip !== cpu.eip };
    return [...wide, ...segments, ip];
  }

  flags() {
    const { cpu: { flags }, before } = this.#machine.look;
    return PC_FLAGS.map(([id, letter, flag, name]) => ({
      id, letter, name, on: flags[flag], changed: before !== null && before.flags[flag] !== flags[flag],
    }));
  }

  setRegister(id: string, value: number) {
    this.#machine.setRegister(id, value);
  }

  flipFlag(id: string) {
    this.#machine.setRegister(id, this.#machine.computer.register(id) ? 0 : 1);
  }

  next() {
    return describeNextPc(this.#machine.computer, { name: (address) => this.#name(address), code: this.addresses.writeCode });
  }

  lastCycle() {
    return null;
  }

  ran(count: number): RanRow[] {
    return this.#machine.computer.recentInstructions(count).map(({ address, text }) => ({ address, text }));
  }

  calls() {
    const { computer } = this.#machine;
    const at = computer.currentInstruction();
    const where = (address: number) => this.addresses.writeCode(address);
    return [
      { address: at, where: where(at), what: "now" },
      ...computer.calls.reverse().map(({ from, from_segment, to, to_segment, kind, interrupt }) => {
        const went = written(to_segment, to);
        const what =
          kind === "interrupt" ? `was interrupted by ${interrupt === 8 ? "the timer" : interrupt === 9 ? "the keyboard" : hex2(interrupt ?? 0)}`
          : kind === "asked" ? `ran INT ${hex2(interrupt ?? 0)}, at ${went}`
          : `called ${went}`;
        return { address: from, where: written(from_segment, from), what };
      }),
    ];
  }

  stack(): { rows: StackRow[]; size: string } {
    const { computer } = this.#machine;
    const { ss } = computer.cpu.segments;
    const top = computer.cpu.esp & 0xffff;
    const count = Math.min(WORDS, (SEGMENT - top) >> 1);
    const bytes = computer.peekRange(ss.base + top, count * 2);
    const back = new Map(
      computer.calls.map(({ back: address, back_segment, stack, frame, kind }) => {
        const size = (stack - frame) & 0xffff;
        const flags = kind === "asked" || kind === "interrupt";
        const words = flags ? 2 : size / 2;
        // A far call leaves the segment there too, and takes as much room for it as for the offset.
        return [frame, { address, name: written(back_segment, address), flags, words, perPart: kind === "near" ? words : words / 2 }];
      }),
    );
    const rows: StackRow[] = [];
    for (let index = 0; index < count; ) {
      const address = ss.base + top + index * 2;
      const call = back.get(address);
      const words = Math.min(call?.words ?? 1, count - index);
      const word = (at: number) => hex4(bytes[at * 2] | (bytes[at * 2 + 1] << 8));
      const offset = Array.from({ length: Math.min(call?.perPart ?? 1, words) }, (_, at) => word(index + at)).reverse().join("");
      // The segment goes on the stack first, and so comes second. People write it first. It is a word, whatever room it has.
      const values = call && words > call.perPart ? `${word(index + call.perPart)}:${offset}` : offset;
      rows.push({ address, values, returnsTo: call ? { address: call.address, name: call.name } : null, note: "" });
      index += words;
      if (call?.flags && index < count) {
        rows.push({ address: address + 4, values: word(index), returnsTo: null, note: "the flags from before the interrupt" });
        index++;
      }
    }
    return { rows, size: "" };
  }

  // Where it is

  describePlace(address: number) {
    const area = this.areaOf(address)?.name;
    return `${this.addresses.writeCode(address)}${area ? ` (in ${area})` : ""}`;
  }

  describeByte(address: number) {
    return this.areaOf(address)?.name ?? "";
  }

  why() {
    const { stop, goal, computer } = this.#machine;
    if (goal) {
      if (goal.address === null) return "Finishing the step.";
      const place = this.addresses.writeCode(goal.address);
      if (goal.kind === "over") return `Stepping over. It pauses when the routine returns to ${place}.`;
      if (goal.kind === "out") return `Stepping out. It pauses when this routine returns to ${place}.`;
      return `Running to ${place}.`;
    }
    // There is a notice about how it ended.
    if (stop?.reason !== "breakpoint") return "";
    const { hit } = stop;
    const code = (address: number) => computer.disassemble(address, 1, this.segmentOf(address))[0]?.text ?? "";
    if (hit.from === null) {
      const at = this.describePlace(hit.address);
      const request = hit.request && computer.lookAhead().request;
      return request ? `Paused at ${at}, before it ${asking(request, request.description)}.` : `Paused at ${at}: ${code(hit.address)}`;
    }
    const when = computer.breakpoints[hit.breakpoint]?.when;
    const [from, to] = [hex2(hit.from), hex2(hit.to ?? 0)];
    const did = when === "read" ? `was read as ${to}` : when === "written" ? `was written with ${to}` : `changed from ${from} to ${to}`;
    const by =
      typeof hit.by === "number" ? `by ${code(hit.by)}, at ${this.addresses.writeCode(hit.by)}`
      : hit.by === "interrupt" ? "by an interrupt starting"
      : hit.by === "request" ? `by DOS or the BIOS${hit.request?.does ? `, asked to ${hit.request.does}` : ""}`
      : "by itself";
    return `Paused: ${this.#name(hit.address)} ${did} ${by}.`;
  }

  stopped() {
    const { stop, ending } = this.#machine;
    return stop ? this.why() || ending : "";
  }

  readonly stuck = "The program is over. Use jump or reset to run something.";

  drawing() {
    return "";
  }

  time() {
    return `${this.#machine.computer.cpu.instructions.toLocaleString("en")} instructions`;
  }

  get moment() {
    return this.#machine.look.cpu.ticks;
  }

  // Code

  layOut(last: Listing | undefined, at: () => CodePlace) {
    const { computer, running, look } = this.#machine;
    const asked = at();
    const { address: place, segment: given } = asked.address > LAST_CODE ? { address: look.at, segment: null } : asked;
    const segment = given !== null && reaches(given, place) ? given : this.segmentOf(place);
    const known = [computer.currentInstruction(), place, ...this.#code.ran.keys(), ...this.#visits.map(({ address }) => address)];
    return layOutPc(computer, { address: place, segment, known }, last, !running);
  }

  row(listing: Listing, row: number): Row {
    return (listing as PcListing).read(row, this.characterOf);
  }

  writeRow(listing: Listing, address: number) {
    return written((listing as PcListing).segment, address);
  }

  noteFor(_: Listing, row: Row, before: Row | null) {
    return row.isCode ? notePc(row.text, before?.isCode ? before.text : "") : "";
  }

  exactly() {
    return "";
  }

  arrows(listing: Listing, rows: Row[], first: number) {
    return arrowsFor(rows, first, listing, isPcJump);
  }

  colored = coloredPc;

  targetOf(address: number, segment: number | null) {
    const line = this.#machine.computer.codeAround(address, 0, 1, segment ?? this.segmentOf(address))[0];
    return line?.target == null ? null : { address: line.target, segment: line.target_segment };
  }

  ranLately() {
    return 0;
  }

  // Memory

  get firstByte() {
    return this.#areas.find(({ name }) => name === "Program")?.start ?? 0;
  }

  characterOf = (byte: number) => (byte >= 0x20 && byte < 0x7f ? String.fromCharCode(byte) : "·");

  useOf() {
    return "" as const;
  }

  /** What each part of memory is for. Past the first megabyte there is only one. */
  map(chosen: number) {
    const { areas, at } = this.#machine.look;
    const holds = ({ start, end }: Region, address: number) => start <= address && address <= end;
    return areas.map((area) => {
      const bytes = area.end - area.start + 1;
      return {
        name: area.name,
        start: area.start,
        from: this.#write(area.start),
        size: bytes < 1024 ? `${bytes} bytes` : `${Math.round(bytes / 1024).toLocaleString("en")} KB`,
        share: area.start < MEGABYTE ? bytes / MEGABYTE : 0,
        isHere: holds(area, at),
        isChosen: holds(area, chosen),
      };
    });
  }

  // Requests

  /** What the program has asked of DOS and the BIOS, latest first. */
  requests() {
    const { computer, api } = this.#machine;
    const { breakpoints } = this.#machine;
    return computer.asked.reverse().map((it) => ({
      address: it.from,
      segment: it.from_segment,
      where: written(it.from_segment, it.from),
      interrupt: it.interrupt,
      number: it.number,
      name: api.requestName(it.interrupt, it.number ?? undefined),
      ...describeAsked(it),
      pauses: breakpoints.some((other) => other.when === "asked" && other.enabled && other.interrupt === it.interrupt && other.number === it.number),
    }));
  }

  // Breakpoints

  breakpoints() {
    const { api, breakpoints } = this.#machine;
    return breakpoints.map((it) => {
      const only = it.condition ? `, if ${this.#describeCondition(it.condition)}` : "";
      if (it.when === "asked") {
        const name = api.requestName(it.interrupt ?? undefined, it.number ?? undefined);
        return { name: name[0].toUpperCase() + name.slice(1), when: `Before it asks${only}`, enabled: it.enabled, hits: it.hits, place: null };
      }
      const words = WHENS[it.when];
      return {
        name: this.#describeRange(it),
        when: `${words[0].toUpperCase()}${words.slice(1)}${only}`,
        enabled: it.enabled,
        hits: it.hits,
        place: { address: it.first, bank: null, isCode: it.when === "run" && !this.whyNoCode(it.first) },
      };
    });
  }

  #describeRange({ first, last, when }: Breakpoint): string {
    const write = when === "run" ? this.addresses.writeCode : this.addresses.write;
    const start = write(first);
    if (first === last) return start;
    // Both ends from one segment, if that reaches.
    const [segment, offset] = start.split(":");
    const end = parseInt(offset, 16) + last - first;
    return offset !== undefined && end < SEGMENT ? `${segment}:${offset}-${hex4(end)}` : `${start}-${this.#write(last)}`;
  }

  #describeCondition({ subject, comparison, value, size }: Condition): string {
    const what = typeof subject === "number" ? `${size === 2 ? "word " : ""}${this.addresses.write(subject)}` : subject.toUpperCase();
    return `${what} ${comparison} ${value > 0xffff ? hex8(value) : value > 0xff ? hex4(value) : hex2(value)}`;
  }

  turnBreakpoint(index: number, enabled: boolean) {
    const all = this.#machine.breakpoints;
    this.#machine.breakpoints = all.with(index, { ...all[index], enabled });
  }

  removeBreakpoint(index: number) {
    this.#machine.breakpoints = this.#machine.breakpoints.toSpliced(index, 1);
  }

  /** What someone typed for a program's requests, or null if it is about an address. */
  readAsked(text: string): { interrupt: number | null; number: number | null } | null {
    const [, kind, one, two] = ASKED.exec(text) ?? [];
    if (kind === undefined) return null;
    const [first, second] = [one, two].map((digits) => (digits === undefined ? null : parseInt(digits, 16)));
    return kind.toLowerCase() === "dos" ? { interrupt: 0x21, number: first } : { interrupt: first, number: second };
  }

  /** Which of the breakpoints are for what someone typed, of one kind or any. */
  find(place: string, when?: When): number[] {
    const asked = this.readAsked(place);
    const range = asked ? null : this.addresses.read(place);
    return this.#machine.breakpoints.flatMap((it, index) => {
      const isIt = asked
        ? it.when === "asked" && (it.interrupt ?? null) === asked.interrupt && (it.number ?? null) === asked.number
        : it.when !== "asked" && (when === undefined || it.when === when) && it.first === range!.first && it.last === range!.last;
      return isIt ? [index] : [];
    });
  }

  addBreakpoint(place: string, when: When, condition: string) {
    const machine = this.#machine;
    const asked = this.readAsked(place);
    const range = asked ? { first: 0, last: 0, when: "asked" as const, ...asked } : { ...reading("place", () => this.addresses.read(place)), when };
    const only = condition.trim() ? reading("condition", () => machine.readCondition(condition)) : null;
    machine.addBreakpoint({ ...range, condition: only });
  }

  stopsAt(first: number, last = first) {
    const here = this.#machine.breakpoints.filter((it) => it.when === "run" && it.first <= last && first <= it.last);
    return { stop: stopsOf(here), stopsAt: here.find((it) => it.first === it.last)?.first };
  }

  chips() {
    return describePcChips(this.#machine.computer);
  }

  explain(subject: Subject) {
    return subject.kind === "entry" && EXPLAINED.has(subject.id) ? explainPlainly(subject.id, (id) => EXPLAINED.has(id)) : null;
  }
}

const reaches = (segment: number, address: number) => segment * 16 <= address && address < segment * 16 + SEGMENT;
export const written = (segment: number, address: number) => `${hex4(segment)}:${hex4(address - segment * 16)}`;
