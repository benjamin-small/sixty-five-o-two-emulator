/** Any of an object's fields, at any depth. */
export type Changes<T> = T extends Uint8Array | unknown[]
  ? T
  : T extends object
    ? { [K in keyof T]?: Changes<T[K]> }
    : T;

/** Why running stopped. */
export interface RunResult {
  /** How many ticks ran. */
  cycles: number;
  /**
   * `"stopped"` if the program ended or can't go on, and `stopped` says why. `"waiting"` if it
   * waits for a key that nobody will press.
   */
  stop: "cycles" | "instruction" | "frame" | "arrived" | "breakpoint" | "stopped" | "waiting";
  /** Which breakpoint it was, if it was one. */
  hit?: Hit;
}

/** Why a program can't go on. */
export interface Stopped {
  /**
   * It ended, it asked for something or chose a mode of the screen that isn't here, an
   * instruction couldn't be done, it switches to another task or to virtual 8086 mode, which
   * aren't here, a real PC would restart, it waits for an interrupt that won't come, or its
   * input has ended.
   */
  reason:
    | "finished" | "unknown_request" | "unknown_mode" | "fault"
    | "task_switch" | "virtual_8086" | "shutdown" | "halted" | "no_more_input";
  /** That in words. */
  message: string;
  /** What it ended with. 0 usually means that all went well. */
  code: number | null;
  /** The instruction it is about, and its segment. */
  address: number | null;
  segment: number | null;
  request: RequestState | null;
}

/** Something that a program asks of DOS or the BIOS. */
export interface RequestState {
  interrupt: number;
  /** What AH says, which tells the requests of one interrupt apart. Null if it doesn't matter. */
  number: number | null;
  /** A short name, such as `"DOS 3D"`. */
  name: string;
  /** What it does, such as `"open a file"`. Null for one that isn't known here. */
  does: string | null;
}

/** A request that a program made, and how it went. */
export interface Asked {
  /** The instruction that asked, and its segment. */
  from: number;
  from_segment: number;
  /**
   * The instruction in 32-bit code that it was for, and its segment. A DOS extender asks for that code, so `from` is in
   * the extender then. Null if the program asked by itself.
   */
  for_program: number | null;
  for_program_segment: number | null;
  interrupt: number;
  number: number | null;
  name: string;
  /** What it asked for, such as `"open a file: LEVEL1.DAT, to read"`. */
  description: string;
  /** How it went, or null while the program still waits. */
  result: string | null;
  /** How often it asked for the same in a row. */
  times: number;
}

/** A file that programs can use. */
export interface DosFile {
  name: string;
  /** How many bytes it has. */
  length: number;
  /** When it was last changed, in the PC's time. */
  modified: string;
  is_read_only: boolean;
  /** Whether a program made or changed it. */
  is_changed: boolean;
  /** Whether you gave the PC a file with this name. */
  is_given: boolean;
}

/** A reason to pause. */
export interface Breakpoint {
  /** The first address it is about. */
  first: number;
  /** The last one. The same as `first` for a single address. */
  last: number;
  /**
   * What has to happen there: an instruction is about to run, or something has read the byte,
   * written to it or changed it. Or the program is about to ask for something, wherever it is.
   */
  when: "run" | "read" | "written" | "changed" | "asked";
  /** For `"asked"`, the interrupt it asks with. Null for any. */
  interrupt: number | null;
  /** For `"asked"`, the number in AH. Null for any. */
  number: number | null;
  /** What else has to be true at that moment. */
  condition: Condition | null;
  /** While false, it does nothing. */
  enabled: boolean;
  /** How often it has paused the PC. */
  hits: number;
}

/**
 * A breakpoint to add. For one address, `address` will do in place of `first`
 * and `last`. A condition can be text, such as `"ax = 5"`.
 */
export type NewBreakpoint = { address?: number; condition?: Condition | string | null } & Partial<
  Omit<Breakpoint, "condition">
>;

/** One comparison, such as `ax = 5`. */
export interface Condition {
  /** A register or a flag by its name, or an address. */
  subject: string | number;
  comparison: "=" | "<>" | "<" | ">";
  value: number;
  /** For an address, how many bytes: 1 or 2. Null for a register or a flag. */
  size: number | null;
}

/** What a breakpoint paused for. */
export interface Hit {
  /** Its place in `breakpoints`. */
  breakpoint: number;
  /** The instruction about to run or to ask, or the byte that was touched. */
  address: number;
  /** The instruction's segment. Null for a byte. */
  segment: number | null;
  /** The byte's value before, or null if it is about an instruction. */
  from: number | null;
  /** Its value after. For a write, the value that was sent. */
  to: number | null;
  /** The address of the instruction that touched it, or what else did. */
  by: number | "interrupt" | "request" | null;
  /** What the program asks for, or what it had asked for when the byte was touched. */
  request: RequestState | null;
}

/** A call or an interrupt that hasn't returned yet. */
export interface Call {
  /** The instruction that made it, and its segment. */
  from: number;
  from_segment: number;
  /** Where it went. */
  to: number;
  to_segment: number;
  /** Where the program carries on once it is over. */
  back: number;
  back_segment: number;
  /** Where the top of the stack was before it. */
  stack: number;
  stack_segment: number;
  /** Where the top of the stack was after it, which is where its return address is. */
  frame: number;
  frame_segment: number;
  /** A `CALL` within a segment or to another, an `INT`, or a chip's interrupt. */
  kind: "near" | "far" | "asked" | "interrupt";
  /** The interrupt's number, for the last two. */
  interrupt: number | null;
}

/** Where a step that isn't finished will end. `"wide"` is where 32-bit code begins. */
export interface Goal {
  kind: "instruction" | "address" | "wide" | "over" | "out";
  /** The address it is going to, if it is known. */
  address: number | null;
}

/** What `change` can change. Each field is also a property of the `Pc` class. */
export interface PcState {
  cpu: CpuState;
  video: VideoState;
  timer: TimerState;
  interrupts: InterruptsState;
  keyboard: KeyboardState;
}

/** The processor. `register` gives one register by any of its names. */
export interface CpuState {
  eax: number;
  ebx: number;
  ecx: number;
  edx: number;
  esi: number;
  edi: number;
  ebp: number;
  esp: number;
  /** How far into the code segment the next instruction is. */
  eip: number;
  segments: Record<"cs" | "ds" | "es" | "ss" | "fs" | "gs", SegmentState>;
  flags: FlagsState;
  /** CR0 to CR3, which control the processor. */
  control: number[];
  /** DR0 to DR7, for breakpoints. Nothing listens to them. */
  debug: number[];
  test: number[];
  segment_table: TableState;
  interrupt_table: TableState;
  /** A second table of segments, which a program can have for itself in protected mode. */
  local_table: SegmentState;
  /** The notes about the current task, which protected mode needs to change rings. */
  task: SegmentState;
  /** The pages that the processor remembers. */
  pages: PageState[];
  /** Waiting for an interrupt. */
  halted: boolean;
  /** Interrupts wait until the next instruction is done. */
  holds_interrupts: boolean;
  /** How many ticks have run. */
  ticks: number;
  /** How many instructions have run. One that repeats counts once. */
  instructions: number;
}

export interface SegmentState {
  /** The number in the register. */
  selector: number;
  /** The address where the segment starts: 16 times that, for DOS programs. */
  base: number;
  /** How far into it a program can go. */
  limit: number;
  /** What it is and who may use it, in the bits of its entry: bits 5 and 6 are its ring, for
   * example. All segments of DOS programs have `0x93`, which lets them read and write. */
  rights: number;
}

/** A page of 4 KB that the processor looked up lately. */
export interface PageState {
  /** Its address for the program. The low bits say what may be done with it. */
  linear: number;
  /** Its address in memory. */
  physical: number;
}

export interface TableState {
  base: number;
  limit: number;
}

export interface FlagsState {
  carry: boolean;
  parity: boolean;
  half_carry: boolean;
  zero: boolean;
  sign: boolean;
  trap: boolean;
  interrupts: boolean;
  down: boolean;
  overflow: boolean;
  /** The rest of the register, as one number. */
  others: number;
}

/** The video card. The Rust documentation for `Video` explains each field. */
export interface VideoState {
  /** Its 256 KB of memory: four bytes for each offset, one from each plane. */
  planes: Uint8Array;
  latches: number[];
  general: number;
  sequencer: number[];
  controller: number[];
  graphics: number[];
  attributes: number[];
  /** Red, green and blue for 256 colors, each from 0 to 63. */
  colors: [number, number, number][];
  color_mask: number;
  chosen: ChosenState;
  /** Registers that a program set, and that change nothing here. */
  ignored: { port: number; index: number }[];
}

/** Which of its registers the card will give or take next. */
export interface ChosenState {
  sequencer: number;
  controller: number;
  graphics: number;
  attribute: number;
  attribute_comes: boolean;
  color_written: number;
  color_read: number;
  color_part: number;
  reads_colors: boolean;
}

/** The timer. The Rust documentation for `Timer` explains each field. */
export interface TimerState {
  channels: ChannelState[];
  /** The tick of the next interrupt, or null if none comes. */
  next: number | null;
  remainder: number;
  speaker: number;
}

export interface ChannelState {
  /** What it counts down from. */
  from: number;
  later: number | null;
  started: number;
  mode: number;
  halves: number;
  written: number | null;
  reads_high: boolean;
  held: number | null;
  is_waiting: boolean;
}

/** The chip that passes interrupts on. Each number has a bit for each of eight lines. */
export interface InterruptsState {
  asked: number;
  masked: number;
  busy: number;
  first: number;
  reads_busy: boolean;
  second_masked: number;
  setup: "Done" | { First: boolean } | { Second: boolean } | "Last";
}

export interface KeyboardState {
  /** The keys that are down. */
  held: KeyName[];
  /** What it has still to send. */
  sending: number[];
  /** What port 60h gives. */
  code: number;
  is_full: boolean;
  /** Whether the next number written to port 60h switches address line 20. */
  switches_line_20: boolean;
  /** The tick at which it sends the next one, or null if there is none. */
  next: number | null;
  /** Whether someone may press a key at any time. */
  is_live: boolean;
}

/** What the next instruction will do. */
export interface Ahead {
  instruction: Line;
  /** The interrupt whose routine comes first instead, if one does. */
  interrupt: number | null;
  /** What it asks DOS or the BIOS for. */
  request: NextRequest | null;
  /** Every byte that it will read or write, in order, apart from the instruction itself. */
  accesses: Access[];
  /** The processor as it will be afterwards. */
  cpu: CpuState;
  /** Whether it will jump to the address it names. Null if that doesn't depend on anything. */
  takes_branch: boolean | null;
}

/** A request that the program is about to make. */
export interface NextRequest extends RequestState {
  /** What it will ask for, such as `"open a file: LEVEL1.DAT, to read"`. */
  description: string;
}

/** A byte that the next instruction will read or write. */
export interface Access {
  address: number;
  /** Its value before, and after. The same for a read. */
  from: number;
  to: number;
  is_write: boolean;
  /** Whether the processor did it to find a page in the program's tables. Then the address is where the byte really is. */
  for_pages: boolean;
}

/** One instruction, ready to print. */
export interface Line {
  address: number;
  /** The segment that its jumps count from. */
  segment: number;
  bytes: Uint8Array;
  text: string;
}

/** A line of a listing. */
export interface CodeLine extends Line {
  /** False for bytes that fit into no instruction. They have no `text`. */
  is_code: boolean;
  /** Where it goes on, or can, if it names that, and the segment it does so in. */
  target: number | null;
  target_segment: number | null;
}

/** A named area of memory. */
export interface Region {
  name: string;
  start: number;
  /** Its last address. */
  end: number;
}

/** One of the voices a sound chip plays with. */
export interface SoundVoice {
  name: string;
  highest: number;
}

/** A bundled DOS program. */
export interface DosProgram {
  /** A short name with no spaces, for links. */
  id: string;
  /** Its file's name. */
  name: string;
  title: string;
  description: string;
  /** What to type after its name, such as `<file>`. Empty if it needs nothing. */
  arguments: string;
  file: Uint8Array;
}

/** A key on the PC's keyboard. */
export type KeyName =
  | "escape" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0" | "-" | "=" | "backspace"
  | "tab" | "q" | "w" | "e" | "r" | "t" | "y" | "u" | "i" | "o" | "p" | "[" | "]" | "enter" | "ctrl"
  | "a" | "s" | "d" | "f" | "g" | "h" | "j" | "k" | "l" | ";" | "'" | "`" | "shift" | "\\"
  | "z" | "x" | "c" | "v" | "b" | "n" | "m" | "comma" | "." | "/" | "right shift"
  | "keypad *" | "alt" | "space" | "caps lock"
  | "f1" | "f2" | "f3" | "f4" | "f5" | "f6" | "f7" | "f8" | "f9" | "f10" | "f11" | "f12"
  | "num lock" | "scroll lock"
  | "keypad 7" | "keypad 8" | "keypad 9" | "keypad -" | "keypad 4" | "keypad 5" | "keypad 6" | "keypad plus"
  | "keypad 1" | "keypad 2" | "keypad 3" | "keypad 0" | "keypad ."
  | "keypad enter" | "right ctrl" | "keypad /" | "right alt"
  | "home" | "up" | "page up" | "left" | "right" | "end" | "down" | "page down" | "insert" | "delete";
