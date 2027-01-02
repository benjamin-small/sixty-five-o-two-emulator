import type { Ahead, Asked, CpuState, FlagsState, Pc, RequestState } from "emu6502-wasm-pc";
import { plural, type Next } from "./ahead";
import type { Chip, Fact } from "./chips";
import { hex2, hex4 } from "./hex";
import type { Part } from "./listing";

/** What programmers call the flags, in the order the processor keeps them, and what a screen reader says. */
export const PC_FLAGS: [id: string, letter: string, flag: Exclude<keyof FlagsState, "others">, name: string][] = [
  ["of", "O", "overflow", "Overflow"],
  ["df", "D", "down", "Down"],
  ["if", "I", "interrupts", "Interrupts on"],
  ["tf", "T", "trap", "Single steps"],
  ["sf", "S", "sign", "Sign"],
  ["zf", "Z", "zero", "Zero"],
  ["af", "A", "half_carry", "Half carry"],
  ["pf", "P", "parity", "Parity"],
  ["cf", "C", "carry", "Carry"],
];

export const WIDE = ["eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"] as const;
export const SEGMENTS = ["cs", "ds", "es", "ss", "fs", "gs"] as const;

export const hex8 = (value: number) => value.toString(16).toUpperCase().padStart(8, "0");

/** What each jump that depends on the flags goes by. After a comparison, `after` says what that found. */
const JUMPS: Record<string, { flags: string; after?: string }> = {
  JO: { flags: "OF = 1" }, JNO: { flags: "OF = 0" },
  JB: { flags: "CF = 1", after: "less" }, JAE: { flags: "CF = 0", after: "not less" },
  JE: { flags: "ZF = 1", after: "equal" }, JNE: { flags: "ZF = 0", after: "not equal" },
  JBE: { flags: "CF = 1 or ZF = 1", after: "not more" }, JA: { flags: "CF = 0 and ZF = 0", after: "more" },
  JS: { flags: "SF = 1" }, JNS: { flags: "SF = 0" },
  JP: { flags: "PF = 1" }, JNP: { flags: "PF = 0" },
  JL: { flags: "SF ≠ OF", after: "less, with signs" }, JGE: { flags: "SF = OF", after: "not less, with signs" },
  JLE: { flags: "ZF = 1 or SF ≠ OF", after: "not more, with signs" }, JG: { flags: "ZF = 0 and SF = OF", after: "more, with signs" },
  JCXZ: { flags: "CX = 0" }, JECXZ: { flags: "ECX = 0" },
};
const COMPARES = /^CMP /;
/** Each of those with the one that jumps whenever it doesn't. */
const OPPOSITES: Record<string, string> = Object.fromEntries(
  [["JO", "JNO"], ["JB", "JAE"], ["JE", "JNE"], ["JBE", "JA"], ["JS", "JNS"], ["JP", "JNP"], ["JL", "JGE"], ["JLE", "JG"]]
    .flatMap(([one, other]) => [[one, other], [other, one]]),
);

const nameOf = (text: string) => /^(?:(?:LOCK|REP\w*) )?\w+/.exec(text)?.[0] ?? text;

/** Instructions that can make the program go on somewhere else. */
const FLOW = /^(J\w+|LOOP\w*|CALL|RET\w*|IRET\w*|INT\w*|HLT)$/;

/** Whether an instruction may go on somewhere else for good, and not come back as from a routine. */
export const isPcJump = (text: string) => /^(J|LOOP)/.test(text);

/** Cut an instruction into parts that each have one color. */
export function coloredPc(text: string): Part[] {
  const name = nameOf(text);
  const isFlow = FLOW.test(name);
  const parts: Part[] = [{ text: name, kind: isFlow ? "flow" : "" }];
  // What is between brackets is in memory. Other numbers are what they are, or where to go.
  const pieces = text.slice(name.length).split(/(\[[^\]]*\]|\b[0-9A-F]+(?::[0-9A-F]+)?\b)/).filter(Boolean);
  for (const piece of pieces) {
    const kind = piece.startsWith("[") ? "variable" : !/^[0-9A-F]/.test(piece) || /[^0-9A-F:]/.test(piece) ? "" : isFlow ? "place" : "number";
    parts.push({ text: piece, kind });
  }
  return parts;
}

/** What a jump goes by, or a number in decimal, if that says more. */
export function notePc(text: string, before: string): string {
  const jump = JUMPS[nameOf(text)];
  if (jump) return `if ${jump.after && COMPARES.test(before) ? `${jump.after}, ${jump.flags}` : jump.flags}`;
  if (FLOW.test(nameOf(text))) return "";
  const [, number] = /(?:^\w+ |,)([0-9A-F]+)$/.exec(text) ?? [];
  if (number === undefined) return "";
  const value = parseInt(number, 16);
  return value > 9 ? `${value}` : "";
}

/** Who a program asks with an interrupt. */
function whom(interrupt: number): string {
  if (interrupt === 0x33) return "the mouse";
  return interrupt >= 0x20 && interrupt <= 0x2f ? "DOS" : "the BIOS";
}

/** `asks DOS to open a file: LEVEL1.DAT, to read`, or `asks DOS: what time is it?` */
export function asking({ interrupt }: Pick<RequestState, "interrupt">, description: string, verb = "asks"): string {
  // Some are questions, with what they are about after a colon.
  const isQuestion = description.includes("?");
  return `${verb} ${whom(interrupt)}${isQuestion ? ":" : " to"} ${description.replace("?: ", "? ")}`;
}

/** One of the lines of the list of requests: what was asked, how it went, and how often. */
export function describeAsked({ interrupt, description, result, times }: Asked): { asked: string; result: string; times: string } {
  const asked = asking({ interrupt }, description, "");
  return {
    asked: `Asked ${asked.trim()}`,
    result: result === null ? "still waiting for an answer" : result,
    times: times > 1 ? `${times} times` : "",
  };
}

/** Bytes that follow each other and are used in the same way. */
interface Use {
  address: number;
  from: number[];
  to: number[];
  isWrite: boolean;
}

/** More than this is no longer one number. */
const LARGEST = 4;
/** An instruction such as POPA touches many. */
const MOST_USES = 4;

function usesOf({ accesses }: Ahead): Use[] {
  const uses: Use[] = [];
  for (const { address, from, to, is_write, for_pages } of accesses) {
    // The processor does those by itself, at no address of the program's.
    if (for_pages) continue;
    const last = uses.at(-1);
    if (last && last.isWrite === is_write && last.address + last.to.length === address && last.to.length < LARGEST) {
      last.from.push(from);
      last.to.push(to);
    } else uses.push({ address, from: [from], to: [to], isWrite: is_write });
  }
  return uses;
}

/** Bytes as one number, which has its lowest first. */
const numberOf = (bytes: number[]) => bytes.toReversed().map(hex2).join("");

interface Places {
  /** An address of a byte, as the program would count it. */
  name: (address: number) => string;
  /** An address in code. */
  code: (address: number) => string;
}

/** What the next instruction will do, in words. */
export function describeNextPc(pc: Pc, { name, code }: Places): Next {
  const { stopped, cpu } = pc;
  if (stopped) return { code: "", begun: false, says: [stopped.reason === "finished" ? "The program has ended." : `It can't go on: ${stopped.message}.`] };
  const ahead = pc.lookAhead();
  const { instruction, interrupt, request } = ahead;
  const begun = pc.nextInstruction() === undefined;
  const says: string[] = [];
  const target = code(ahead.cpu.segments.cs.base + ahead.cpu.eip);
  if (interrupt !== null) {
    const who = interrupt === 8 ? "the timer" : interrupt === 9 ? "the keyboard" : `interrupt ${hex2(interrupt)}`;
    return { code: "", begun: false, says: [`First ${who} interrupts.`, `The flags and ${code(pc.currentInstruction())} go on the stack, to find the way back`, `goes to ${target}`] };
  }
  if (cpu.halted && ahead.cpu.halted) says.push("waits for the next interrupt");
  if (request) says.push(asking(request, request.description));
  const uses = usesOf(ahead);
  const isCall = instruction.text.startsWith("CALL") || instruction.text.startsWith("INT");
  if (isCall && !request) says.push("puts the way back on the stack");
  for (const [index, { address, from, to, isWrite }] of uses.slice(0, MOST_USES).entries()) {
    const at = name(address);
    const isSame = (other?: Use) => other !== undefined && other.address === address && other.to.length === to.length;
    if (!isWrite && isSame(uses[index + 1]) && uses[index + 1].isWrite) continue;
    if (isCall && isWrite) continue;
    if (/^PUSH/.test(instruction.text) && isWrite) says.push(`puts ${numberOf(to)} on the stack, at ${at}`);
    else if (/^POP/.test(instruction.text) && !isWrite) says.push(`takes ${numberOf(to)} off the stack, from ${at}`);
    else if (isWrite && isSame(uses[index - 1])) says.push(`changes ${at} from ${numberOf(from)} to ${numberOf(to)}`);
    else says.push(isWrite ? `writes ${numberOf(to)} to ${at}` : `reads ${at} and finds ${numberOf(to)}`);
  }
  if (uses.length > MOST_USES) says.push(`uses ${uses.length - MOST_USES} more places`);
  const goes = whereNext(ahead, instruction.address + instruction.bytes.length, target);
  if (goes) says.push(goes);
  const changes = changesPc(cpu, ahead.cpu);
  if (changes.length > 0) says.push(changes.join(", "));
  else if (!goes && !request && !uses.some(({ isWrite }) => isWrite)) says.push("no register or flag changes");
  return { code: instruction.text, begun, says };
}

function whereNext({ takes_branch, instruction, cpu, request }: Ahead, below: number, target: string): string {
  const name = nameOf(instruction.text);
  if (takes_branch !== null) {
    const why = JUMPS[takes_branch ? name : OPPOSITES[name]]?.flags;
    const because = why ? `, as ${why}` : name.startsWith("LOOP") ? (takes_branch ? ", as it isn't done" : ", as it is done") : "";
    return takes_branch ? `jumps to ${target}${because}` : `carries on below${because}`;
  }
  const next = cpu.segments.cs.base + cpu.eip;
  // One that repeats stays where it is until it is done.
  if (next === below || request || next === instruction.address) return "";
  return `${name.startsWith("RET") || name.startsWith("IRET") ? "goes back" : "goes"} to ${target}`;
}

function changesPc(now: CpuState, then: CpuState): string[] {
  const changes: string[] = [];
  for (const register of WIDE) {
    const [from, to] = [now[register], then[register]];
    if (from === to) continue;
    // What a 16-bit program changes is the lower half, which has a name of its own.
    const isWide = from >>> 16 !== to >>> 16;
    const [name, write] = isWide ? [register, hex8] : [register.slice(1), (value: number) => hex4(value & 0xffff)];
    changes.push(`${name.toUpperCase()} goes from ${write(from)} to ${write(to)}`);
  }
  for (const segment of SEGMENTS) {
    const [from, to] = [now, then].map((cpu) => cpu.segments[segment].selector);
    if (from !== to && segment !== "cs") changes.push(`${segment.toUpperCase()} goes from ${hex4(from)} to ${hex4(to)}`);
  }
  for (const [id, , flag] of PC_FLAGS) {
    if (now.flags[flag] !== then.flags[flag]) changes.push(`${id.toUpperCase()} becomes ${Number(then.flags[flag])}`);
  }
  return changes;
}

/** How fast the timer's clock ticks, in a second. */
const TIMER = 1_193_182;
/** What is on each of the first eight lines to the processor. */
const LINES = ["the timer", "the keyboard", "line 2", "line 3", "line 4", "line 5", "the disk", "line 7"];

const listed = (bits: number) => LINES.filter((_, line) => (bits >> line) & 1).join(", ").replace(/^./, (first) => first.toUpperCase());

/** What the chips besides the processor are up to. */
export function describePcChips(pc: Pc): Chip[] {
  const { video, timer, interrupts, keyboard, width, height } = pc;
  const text = pc.text();
  const start = (video.controller[0x0c] << 8) | video.controller[0x0d];
  const shape = text ? `Text, ${text.length} lines of ${Math.max(...text.map((line) => line.length))}` : "Graphics";
  const perSecond = TIMER / (timer.channels[0].from || 0x10000);
  const speaker = timer.channels[2];
  const card: Fact[] = [
    { name: "Shows", text: `${shape}, in ${width} by ${height} dots` },
    { name: "Starts at", text: `Offset ${hex4(start)} of its memory` },
    { name: "Draws", text: "70 pictures a second" },
    { name: "Writes go to", text: planes(video.sequencer[2]) },
  ];
  return [
    { name: "Video card", facts: card },
    {
      name: "Timer",
      facts: [
        { name: "Interrupts", text: timer.next === null ? "None for now" : `${perSecond.toFixed(1)} times a second, as it counts down from ${timer.channels[0].from || 0x10000}` },
        { name: "Speaker", text: (timer.speaker & 3) === 3 ? `On, at ${Math.round(TIMER / (speaker.from || 0x10000))} Hz, which the page doesn't play yet` : "Off" },
      ],
    },
    {
      name: "Interrupt chip",
      facts: [
        { name: "Waiting", text: listed(interrupts.asked & ~interrupts.masked) || "Nothing" },
        { name: "Being served", text: listed(interrupts.busy) || "Nothing" },
        { name: "Switched off", text: listed(interrupts.masked) || "Nothing" },
      ],
    },
    {
      name: "Keyboard",
      facts: [
        { name: "Held down", text: keyboard.held.join(", ") || "Nothing" },
        { name: "Last code", text: `${hex2(keyboard.code)}${keyboard.is_full ? ", which the program hasn't read" : ""}` },
        { name: "Still to send", text: keyboard.sending.length > 0 ? plural(keyboard.sending.length, "code") : "Nothing" },
      ],
    },
  ];
}

/** Which of the card's four layers of memory take what a program writes. */
function planes(mask: number): string {
  const on = [0, 1, 2, 3].filter((plane) => (mask >> plane) & 1);
  if (on.length === 4) return "All four layers of its memory";
  return on.length === 0 ? "None of its memory" : `Layer ${on.join(" and ")} of its memory`;
}
