/** Any of an object's fields, at any depth. */
export type Changes<T> = T extends Uint8Array | Uint32Array | unknown[]
  ? T
  : T extends object
    ? { [K in keyof T]?: Changes<T[K]> }
    : T;

/** Why running stopped. */
export interface RunResult {
  /** How many clock cycles ran. */
  cycles: number;
  stop: "cycles" | "instruction" | "frame" | "arrived" | "breakpoint" | "jammed";
  /** Which breakpoint it was, if it was one. */
  hit?: Hit;
}

/** A reason to pause. */
export interface Breakpoint {
  /** The first address it is about. */
  first: number;
  /** The last one. The same as `first` for a single address. */
  last: number;
  /**
   * What has to happen there: an instruction is about to run, or one has read
   * the byte, written to it or changed it.
   */
  when: "run" | "read" | "written" | "changed";
  /** The bank that has to be showing there, on an NES. Null for any. */
  bank: number | null;
  /** What else has to be true at that moment. */
  condition: Condition | null;
  /** While false, it does nothing. */
  enabled: boolean;
  /** How often it has paused the C64. */
  hits: number;
}

/**
 * A breakpoint to add. For one address, `address` will do in place of `first`
 * and `last`. A condition can be text, such as `"x = 5"`.
 */
export type NewBreakpoint = { address?: number; condition?: Condition | string | null } & Partial<
  Omit<Breakpoint, "condition">
>;

/** One comparison, such as `x = 5`. */
export interface Condition {
  /** A register, a flag (0 or 1), or the address of a byte. */
  subject: "a" | "x" | "y" | "sp" | "pc" | "n" | "v" | "d" | "i" | "z" | "c" | number;
  comparison: "=" | "<>" | "<" | ">";
  value: number;
}

/** What a breakpoint paused for. */
export interface Hit {
  /** Its place in `breakpoints`. */
  breakpoint: number;
  /** The instruction about to run, or the byte that was touched. */
  address: number;
  /** The byte's value before, or null if an instruction is about to run. */
  from: number | null;
  /** Its value after. For a write, the value that was sent. */
  to: number | null;
  /** The address of the instruction that touched it, or what else did. */
  by: number | "interrupt" | "hardware" | null;
}

/** A call or an interrupt that hasn't returned yet. */
export interface Call {
  /** The instruction that made it, or the one an interrupt came before. */
  from: number;
  /** Where it went. */
  to: number;
  /** The stack pointer before it. */
  sp: number;
  kind: "subroutine" | "brk" | "irq" | "nmi";
}

/** Where a step that isn't finished will end. */
export interface Goal {
  kind: "instruction" | "frame" | "address" | "over" | "out";
  /** The address it is going to, if it is known. */
  address: number | null;
}

/** Everything about a C64. Each field is also a property of the `C64` class. */
export interface C64State {
  cpu: CpuState;
  ram: Uint8Array;
  color_memory: Uint8Array;
  port: PortState;
  vic: VicState;
  sid: SidState;
  cia1: CiaState;
  cia2: CiaState;
  keyboard: KeyboardState;
  joystick1: JoystickState;
  joystick2: JoystickState;
  roms: RomFiles;
  unsupported: UnsupportedState;
  activity: ActivityState;
}

/** The processor. */
export interface CpuState {
  /** The accumulator, where arithmetic happens. */
  a: number;
  x: number;
  y: number;
  /** The stack pointer: the low byte of the next free slot at $0100-$01FF. */
  sp: number;
  /** The program counter: the address of the next program byte. */
  pc: number;
  flags: FlagsState;
  /** The instruction in progress. */
  current: CurrentState;
  /** Input line: true while something asks for a maskable interrupt. */
  irq: boolean;
  /** Input line: a change from false to true triggers one interrupt. */
  nmi: boolean;
  /** Input line: while false, the processor waits on its next read. */
  rdy: boolean;
  nmi_pending: boolean;
  nmi_previous: boolean;
  interrupt_due: boolean;
  interrupt_due_at_branch: boolean;
  /** Whether it can add in decimal. The NES's processor can't. */
  has_decimal: boolean;
  /** Clock cycles since the processor was created. */
  cycles: number;
}

export interface FlagsState {
  negative: boolean;
  overflow: boolean;
  decimal: boolean;
  interrupt_disable: boolean;
  zero: boolean;
  carry: boolean;
}

/** The processor's scratch values. */
export interface CurrentState {
  /** A read or write made by a chip other than the processor. */
export interface OtherAccess {
  address: number;
  value: number;
  is_write: boolean;
}

/** What the next cycle will do. */
  stage: StageName;
  opcode: OpcodeState;
  /** How many of the instruction's cycles have finished. */
  cycle: number;
  address: number;
  base: number;
  pointer: number;
  value: number;
  /** Set while an interrupt is serviced in place of an instruction. */
  servicing: "Reset" | "Nmi" | "Irq" | null;
}

/** To change the opcode, set `byte`. The rest follows from it. */
export interface OpcodeState {
  byte: number;
  mnemonic: string;
  mode: string;
  undocumented: boolean;
}

/** What one clock cycle of an instruction does. */
export type StageName =
  | "FetchOpcode" | "DiscardNext" | "Immediate" | "AddressLow" | "AddressHigh"
  | "IndexZeroPage" | "PointerAddress" | "IndexPointer" | "PointerLow" | "PointerHigh"
  | "FixPage" | "Read" | "WriteBack" | "Write" | "BranchOffset"
  | "BranchTaken" | "BranchFixPage" | "StackPeek" | "Push" | "Pull"
  | "PushPcHigh" | "PushPcLow" | "PushStatus" | "PullStatus" | "PullPcLow"
  | "PullPcHigh" | "FinishReturn" | "VectorLow" | "VectorHigh" | "Jammed";

/** What happened on the bus in one clock cycle. */
export interface BusCycle {
  /** The value of `cpu.cycles` when it began. */
  cycle: number;
  address: number;
  value: number;
  is_write: boolean;
  stage: StageName;
  /** True if the processor was paused, so the cycle did nothing. */
  stalled: boolean;
  is_opcode_fetch: boolean;
  /** What another chip did on the bus instead, while the processor was paused. */
  other: OtherAccess | null;
  /** What the cycle was for, in plain words. */
  purpose: string;
}

/** What the next cycle will do. */
export interface NextAccess {
  address: number;
  /** The value to be written, or null for a read. */
  write: number | null;
}

/** The processor's own pins. */
export interface PortState {
  direction: number;
  data: number;
  held: number;
}

/** The video chip. The Rust documentation for `Vic` explains each field. */
export interface VicState {
  registers: Uint8Array;
  /** The line being drawn, from 0 to 311. */
  line: number;
  /** The clock cycle within the line, from 1 to 63. */
  cycle: number;
  /** How many frames have been finished. */
  frame: number;
  last_text_frame: number | null;
  interrupts: number;
  line_matched: boolean;
  screen_enabled: boolean;
  bad_line: boolean;
  bus_requested: number;
  displaying: boolean;
  position: number;
  row_start: number;
  character_line: number;
  column: number;
  row_characters: Uint8Array;
  row_colors: Uint8Array;
  fetched: [CellState | null, CellState | null];
  scroll_right: number;
  drawing: CellState;
  color_bits: number;
  second_of_pair: boolean;
  border: boolean;
  vertical_border: boolean;
  last_registers: Uint8Array;
  last_read: number;
  /** One color number per pixel, row by row. */
  picture: Uint8Array;
}

export interface CellState {
  pixels: number;
  character: number;
  color: number;
}

/** The sound chip. It makes no sound yet. */
export interface SidState {
  registers: Uint8Array;
}

/** A timer chip. */
export interface CiaState {
  port_a: number;
  port_b: number;
  direction_a: number;
  direction_b: number;
  timer_a: TimerState;
  timer_b: TimerState;
  clock: ClockState;
  serial: number;
  events: number;
  enabled: number;
  interrupt_due: [boolean, boolean];
  interrupting: boolean;
}

export interface TimerState {
  counter: number;
  latch: number;
  control: number;
  feeding: boolean;
  counting: [boolean, boolean, boolean, boolean];
  loading: [boolean, boolean, boolean];
  was_one_shot: boolean;
  toggle: boolean;
  pulse: boolean;
}

export interface ClockState {
  time: TimeState;
  alarm: TimeState;
  frozen: TimeState | null;
  stopped: boolean;
  swings: number;
  progress: number;
}

export interface TimeState {
  tenths: number;
  seconds: number;
  minutes: number;
  hours: number;
}

export interface KeyboardState {
  /** One number per column, with a bit set for each key that is down. */
  columns: number[];
  restore: boolean;
}

export interface JoystickState {
  up: boolean;
  down: boolean;
  left: boolean;
  right: boolean;
  fire: boolean;
}

/** The system software. A ROM that is null isn't there. */
export interface RomFiles {
  kernal: Uint8Array | null;
  basic: Uint8Array | null;
  characters: Uint8Array | null;
}

export interface UnsupportedState {
  sprites: boolean;
  bitmap: boolean;
  sound: boolean;
}

/** What the processor has been touching: one count per address. */
export interface ActivityState {
  /** While false, nothing is recorded. */
  enabled: boolean;
  reads: Uint32Array;
  writes: Uint32Array;
  fetches: Uint32Array;
  recent: BusCycle[];
  recent_limit: number;
}

/** One instruction, ready to print. */
export interface Line {
  address: number;
  bytes: Uint8Array;
  text: string;
  undocumented: boolean;
}

/** A named area of memory. */
export interface Region {
  name: string;
  start: number;
  /** Its last address. */
  end: number;
}

/** A bundled program. */
export interface Program {
  /** A short name with no spaces, for links. */
  id: string;
  name: string;
  description: string;
  /** The computer it is for. */
  computer: "c64" | "nes";
  /** Its file: a `.prg` for the C64, or a `.nes`. */
  file: Uint8Array;
  /** Its routines and variables, lowest address first. */
  labels: Label[];
  /** A few console commands worth trying while it runs. */
  suggestions: string[];
  /** How it is meant to be used. */
  controls: "joystick" | "keyboard" | "controller";
}

export interface Label {
  address: number;
  /** The only bank it is in, if others have something else at its address. */
  bank?: number;
  name: string;
  /** Whether it is a routine, or a place in one, and not data. */
  code?: boolean;
  /** How many bytes it has, if it isn't code. */
  size?: number;
}

/** A key on the C64's keyboard. */
export type KeyName =
  | "Delete" | "Return" | "CursorRight" | "F7" | "F1" | "F3" | "F5" | "CursorDown"
  | "Three" | "W" | "A" | "Four" | "Z" | "S" | "E" | "LeftShift"
  | "Five" | "R" | "D" | "Six" | "C" | "F" | "T" | "X"
  | "Seven" | "Y" | "G" | "Eight" | "B" | "H" | "U" | "V"
  | "Nine" | "I" | "J" | "Zero" | "M" | "K" | "O" | "N"
  | "Plus" | "P" | "L" | "Minus" | "Period" | "Colon" | "At" | "Comma"
  | "Pound" | "Asterisk" | "Semicolon" | "Home" | "RightShift" | "Equals" | "UpArrow" | "Slash"
  | "One" | "LeftArrow" | "Control" | "Two" | "Space" | "Commodore" | "Q" | "RunStop"
  | "Restore";
