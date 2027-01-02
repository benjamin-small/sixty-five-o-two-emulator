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
  /** How often it has paused the machine. */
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
  sound: SoundState;
  activity: ActivityState;
  /** Where the instruction in progress is. */
  instruction: number;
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

/** A read or write made by a chip other than the processor. */
export interface OtherAccess {
  address: number;
  value: number;
  is_write: boolean;
}

/** An instruction that names an address. */
export interface Use {
  /** Where the instruction is. */
  by: number;
  /** The address it names. If it adds X or Y, this is before adding. */
  address: number;
  /**
   * What it does there: calls it, jumps to it, always or if a flag says so, reads the
   * byte, writes to it, or does both, as `INC` does.
   */
  kind: "call" | "jump" | "branch" | "read" | "write" | "change";
}

/** Instructions that always run one after the other, from the first to the last. */
export interface Block {
  /** The address of its first instruction. */
  start: number;
  /** Its instructions, in the order they run. There is always one. */
  lines: Line[];
  /**
   * Where the processor can go from the end. After a branch there are two ways, "taken"
   * first. Empty after `RTS`, and after a jump through a pointer, which could go anywhere.
   */
  ways: Way[];
}

/** A way on from the end of a block. */
export interface Way {
  /** The address it goes to: the start of another block, or of another routine. */
  to: number;
  /**
   * Why: it is the next instruction, a `JMP` goes there, a branch does if its flag says
   * so, or it is what comes after a branch that doesn't.
   */
  kind: "on" | "jump" | "taken" | "notTaken";
  /** Whether another routine starts there. That one's blocks aren't in the list. */
  leaves: boolean;
}

/** What the next instruction will do. */
export interface Ahead {
  /** The instruction, or null if an interrupt comes first. */
  instruction: Line | null;
  /** The interrupt that the processor will start to handle instead. */
  interrupt: CurrentState["servicing"];
  /** Everything that will happen on the bus, in order, waiting included. */
  cycles: BusCycle[];
  /** The processor as it will be afterwards. */
  cpu: CpuState;
  /** Whether it will jump to the address it names. Null if it isn't a branch. */
  takes_branch: boolean | null;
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

/** A register of a chip. Reading it and storing in it can be about different things. */
export interface RegisterState {
  /** What reading it gives. Null if it can only be told things, as with most of a sound chip. */
  reads: number | null;
  /** Which bits of that a chip answers with. The others are whatever was left on the wires. */
  answers: number;
  /** What it was last told, as far as that is known. Null if nothing is kept. */
  stored: number | null;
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
  /** The value of `frame` when characters were last drawn in view. */
  last_text_frame: number | null;
  /** The same for a bitmap. */
  last_bitmap_frame: number | null;
  /** Which of the 25 rows were a bitmap when they were last drawn. */
  bitmap_rows: boolean[];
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
  /** The column whose color the chip has just missed, as the processor had the bus. */
  missed_color: number | null;
  fetched: [CellState | null, CellState | null];
  scroll_right: number;
  drawing: CellState;
  color_bits: number;
  second_of_pair: boolean;
  border: boolean;
  vertical_border: boolean;
  /** Whether the bottom of the text area is reached, so that the border is about to close. */
  bottom_reached: boolean;
  /** All eight, in order. To change one, send the whole list. */
  sprites: SpriteState[];
  /** The sprite, and which of its three bytes, that the chip has just missed. */
  missed_byte: [number, number] | null;
  /** Which sprites have touched another one, with a bit for each. */
  touched_sprites: number;
  /** Which have touched the picture, not counting its background. */
  touched_picture: number;
  last_registers: Uint8Array;
  /** The next address it reads just so that memory doesn't forget it, from $3F00. */
  refresh: number;
  last_read: number;
  /** One color number per pixel, row by row. */
  picture: Uint8Array;
  /**
   * What the chip did on each of the 63 cycles of a line. Cycle 1 comes first.
   * Those after `cycle` haven't been reached yet, and are from the line before.
   */
  line_cycles: LineCycle[];
  /** Each time a sprite has started so far in this frame. */
  sprites_shown: SpriteShown[];
  /** Each time one was shown in the last whole frame. */
  last_sprites_shown: SpriteShown[];
}

/** What the video chip did on one clock cycle of a line. */
export interface LineCycle {
  /** What it read in the first half, which is always its own. */
  first: VideoRead;
  /** What it read in the second half, if it had the bus and something to read. */
  second: VideoRead | null;
  /** Whether it asked the processor to stay off the bus. */
  asked_to_wait: boolean;
  /** Whether the processor waited. In the middle of writing, it goes on for a while. */
  waited: boolean;
}

/**
 * Why the video chip reads a byte: for nothing, as it can't leave its turn out;
 * to keep memory from forgetting; for a character, two of a bitmap's colors, or the
 * dots of either; or for where a sprite's shape is, or the shape itself.
 */
export type VideoPurpose = "Nothing" | "Refresh" | "Character" | "BitmapColors" | "Dots" | "SpritePointer" | "SpriteShape";

/** One byte that the video chip read. */
export interface VideoRead {
  purpose: VideoPurpose;
  /** Which sprite it was for, from 0 to 7, if it was for one. */
  sprite: number | null;
  /** Where it read, counting from the start of memory. */
  address: number;
  value: number;
  /** Whether it came from the ROM with the character shapes, which hides the RAM there. */
  from_character_rom: boolean;
}

/** One time that a sprite was shown. How it looks is from when the beam first got to it. */
export interface SpriteShown {
  /** Which sprite it was, from 0 to 7. */
  number: number;
  /** How far across its left edge was. The text area starts at 24. */
  x: number;
  /** The line it started on. It is drawn from the next one down. */
  line: number;
  /** How many lines of it have been fetched so far, up to 21, or 42 if it is tall. */
  lines: number;
  /** Where its shape was. */
  address: number;
  /** Its shape as the chip read it, three bytes to a row. */
  shape: Uint8Array;
  /** Its own color, then the two that all sprites in multicolor share. */
  colors: [number, number, number];
  multicolor: boolean;
  /** Whether it was twice as wide. */
  wide: boolean;
  /** Whether it was twice as tall. */
  tall: boolean;
  /** Whether it was behind the picture. */
  behind: boolean;
  /** Whether any of its dots made it into the picture. */
  seen: boolean;
  /** Which other sprites it has touched, with a bit for each. */
  touched_sprites: number;
  touched_picture: boolean;
  /** Whether the beam has got to it. Until then how it looks can still change. */
  begun: boolean;
  /** Whether its place, shape, colors or size changed after that. */
  changed: boolean;
}

export interface CellState {
  pixels: number;
  character: number;
  color: number;
}

/** One sprite, partway through being fetched and drawn. */
export interface SpriteState {
  /** Whether the chip fetches it on each line, which takes time from the processor. */
  fetching: boolean;
  showing: boolean;
  /** Which of its 63 bytes this line starts at. */
  row_start: number;
  /** Which byte is fetched next. */
  position: number;
  /** Whether the next line moves on to the next row. */
  next_row: boolean;
  /** Where its shape is, in steps of 64 bytes, within the 16K the chip sees. */
  pointer: number;
  /** The three bytes of the row fetched last. */
  fetched: [number, number, number];
  /** The dots still to be drawn on this line, from the top bit down. */
  pixels: number;
  pixels_left: number;
  /** Whether the beam is at the sprite. */
  drawing: boolean;
  /** Whether drawing is held up because it is being fetched. */
  held: boolean;
  color_bits: number;
  second_of_wide: boolean;
  second_of_pair: boolean;
}

/** The C64's sound chip. The Rust documentation for `Sid` explains each field. */
export interface SidState {
  registers: Uint8Array;
  voices: SidVoiceState[];
  bus: number;
  bus_stays: number;
  /** What was last written to it, oldest first. */
  writes: RegisterWrite[];
  most_writes: number;
}

/** What a voice of the C64 is playing. */
export interface SidNoteState {
  /** How many waves a second. Null for noise, which has no pitch, and in silence. */
  hertz: number | null;
  /** How loud the note is, from 0 to 255. */
  level: number;
  /** Whether it is rising or fading, or null in silence. */
  stage: EnvelopeStageName | null;
  /** The level it stays at while the program holds it, from 0 to 255. */
  holds_at: number;
  /** Whether it stays there until the program lets go. Otherwise it fades to nothing by itself. */
  holds: boolean;
  /** Why nothing is heard from it, or null if something is. */
  silent: SidSilenceName | null;
}

/**
 * Over: its note was let go of and has faded away, or there never was one. Faded: its note is
 * still held, but has faded to nothing. Starting: a note was just started. NoWave: no wave is
 * chosen. Stopped: the wave is held at its start. Still: its pitch is 0. Flat: its pulse is always
 * high. Stuck: the noise has nothing but zeros left. Off: the third voice is switched off.
 * Filtered: the filter lets nothing through. Quiet: the volume is 0.
 */
export type SidSilenceName =
  | "Over" | "Faded" | "Starting" | "NoWave" | "Stopped" | "Still" | "Flat" | "Stuck" | "Off" | "Filtered" | "Quiet";

export interface SidVoiceState {
  /** How far through its wave it is, of 16,777,216. */
  phase: number;
  pulse_is_high: boolean;
  /** How high its wave is, from 0 to 4,095. */
  wave: number;
  wave_stays: number;
  noise: number;
  noise_moving: number;
  held_at_start: number;
  envelope: EnvelopeState;
}

/** How a note rises and fades. */
export interface EnvelopeState {
  /** How loud the note is, from 0 to 255. */
  level: number;
  shown: number;
  stage: EnvelopeStageName;
  rate: EnvelopeStageName;
  timer: number;
  slowed_by: number;
  slowed: number;
  ended: boolean;
  /** Whether a program is holding the note. */
  held: boolean;
  held_for: number;
  acts_in: number;
  steps_in: number;
}

/** Attack: getting louder. Decay: fading to where it holds. Release: let go of, and fading away. */
export type EnvelopeStageName = "Attack" | "Decay" | "Release";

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

/** One of the voices a sound chip plays with. */
export interface SoundVoice {
  /** What to call it, such as "Triangle". */
  name: string;
  /** The highest level it can have, for drawing its wave. */
  highest: number;
}

/** What a machine plays. The Rust documentation for `Sound` explains each field. */
export interface SoundState {
  /** While false, nothing is collected. */
  enabled: boolean;
  /** How many samples to make for each second of the machine's own time. */
  rate: number;
  clock: number;
  /** What is ready, oldest first. */
  samples: Int16Array;
  /** The most samples to keep. */
  limit: number;
  /** One for each voice, up to eight. */
  muted: boolean[];
  /** Every voice's level at each of the latest samples, oldest first. */
  recent: number[][];
  recent_limit: number;
  filters: FilterState[];
  /** What the filter inside the chip remembers, on a C64. */
  chip_filter: ChipFilterState;
  heard: [number[], boolean[]] | null;
  level: number;
  progress: number;
  wave: number;
  coming: number[];
}

export interface ChipFilterState {
  low: number;
  middle: number;
}

export interface FilterState {
  /** Which side of `hertz` it takes away. */
  cuts: "Below" | "Above";
  hertz: number;
  smooth: number;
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

/** A name or a comment that someone gave an address, or both. `readNotes` gives these. */
export interface Note extends Label {
  /** Empty if there is only a comment. */
  name: string;
  /** In one line. Empty if there is only a name. */
  comment: string;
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

/** Everything about an NES. Each field is also a property of the `Nes` class. */
export interface NesState {
  cpu: CpuState;
  ram: Uint8Array;
  ppu: PpuState;
  apu: ApuState;
  copier: CopierState;
  controller1: ControllerState;
  controller2: ControllerState;
  cartridge: CartridgeState;
  bus: number;
  instruction: [number, number | null];
  /** What was last stored in each register: the video chip's eight, then 0x4000 to 0x4017. */
  last_stores: Uint8Array;
  /** What it plays, for a script to take. Off until `enabled` is set. */
  sound: SoundState;
  activity: ActivityState;
}

/** The NES's video chip. The Rust documentation for `Ppu` explains each field. */
export interface PpuState {
  control: number;
  mask: number;
  vblank: boolean;
  sprite_zero_hit: boolean;
  sprite_overflow: boolean;
  sprite_address: number;
  /** 64 sprites of four bytes: line, shape, attributes, distance from the left. */
  sprites: Uint8Array;
  line_sprites: Uint8Array;
  search: SpriteSearchState;
  loaded: LineSpriteState[];
  loaded_count: number;
  loaded_first: boolean;
  address: number;
  next_address: number;
  fine_x: number;
  second_write: boolean;
  read_buffer: number;
  last_data_read: number;
  background: BackgroundState;
  screens: Uint8Array;
  palette: Uint8Array;
  /** The line being drawn, from 0 to 261. */
  line: number;
  /** The dot within the line, from 0 to 340. */
  dot: number;
  dots: number;
  odd_frame: boolean;
  ready: boolean;
  was_showing: number;
  missed_vblank: boolean;
  bus: number;
  bus_fades: number[];
  /** One color number per pixel, row by row. */
  picture: Uint8Array;
  tints: Uint8Array;
  /** How many frames have been finished. */
  frame: number;
}

export interface SpriteSearchState {
  latch: number;
  copied: number;
  left: number;
  done: boolean;
  has_first: boolean;
}

export interface LineSpriteState {
  x: number;
  attributes: number;
  low: number;
  high: number;
}

export interface BackgroundState {
  tile: number;
  colors: number;
  low: number;
  high: number;
  low_pixels: number;
  high_pixels: number;
  low_colors: number;
  high_colors: number;
}

/** The NES's sound chip. The Rust documentation for `Apu` explains each field. */
export interface ApuState {
  /** Two pulses, a triangle and noise. */
  voices: VoiceState[];
  /** How each of the pulses slides. */
  slides: SlideState[];
  triangle_left: number;
  triangle_restarts: boolean;
  noise: number;
  recording: RecordingState;
  frame_control: number;
  frame_cycle: number;
  restart_in: number;
  interrupting: boolean;
  can_read: boolean;
  /** What was last written to it, oldest first. */
  writes: RegisterWrite[];
  most_writes: number;
}

/** What a voice of the NES is playing. */
export interface NoteState {
  /** How many waves a second. Null for noise, which has no pitch, and in silence. */
  hertz: number | null;
  /** How loud it is, from 0 to 15. */
  volume: number;
  /** Whether it goes on until a program stops it. Otherwise it ends by itself. */
  holds: boolean;
  /** How many waves a second it will have after its next slide, or null if it isn't sliding. */
  slides_to: number | null;
  /** Why nothing is heard from it, or null if something is. */
  silent: SilenceName | null;
}

/**
 * Off: it is switched off. Over: its note has ended. Starting: a note was just started, and
 * will be heard in a moment. Stopped: the triangle's second timer ran out. TooHigh and TooLow:
 * a pulse can't play that, or slide there. Quiet: its volume is 0. Stuck: the noise has nothing
 * but zeros left.
 */
export type SilenceName = "Off" | "Over" | "Starting" | "Stopped" | "TooHigh" | "TooLow" | "Quiet" | "Stuck";

/** Telling a chip something, by writing to one of its registers. */
export interface RegisterWrite {
  cycle: number;
  /** Where the instruction that did it is, or null if a script did it with `busWrite`. */
  instruction: number | null;
  instruction_bank: number | null;
  address: number;
  value: number;
}

export interface VoiceState {
  registers: number[];
  enabled: boolean;
  length: number;
  holds: boolean;
  next_holds: boolean | null;
  next_length: number | null;
  timer: number;
  step: number;
  fade: FadeState;
}

/** How a note fades away. */
export interface FadeState {
  volume: number;
  timer: number;
  restarts: boolean;
}

/** How a pulse's pitch slides. */
export interface SlideState {
  timer: number;
  restarts: boolean;
}

export interface RecordingState {
  registers: number[];
  address: number;
  left: number;
  buffer: number | null;
  bits: number;
  bits_left: number;
  silent: boolean;
  timer: number;
  level: number;
  interrupting: boolean;
  start_in: number;
}

/** What copies sprites while the processor is paused. */
export interface CopierState {
  page: number | null;
  done: number;
  byte: number | null;
  has_paused: boolean;
  sound_waited: number;
}

export interface ControllerState {
  /** What is held down. Change this to play. */
  buttons: ButtonsState;
  waiting: number;
  looking: boolean;
  last_read: number | null;
  sent: number;
}

export interface ButtonsState {
  a: boolean;
  b: boolean;
  select: boolean;
  start: boolean;
  up: boolean;
  down: boolean;
  left: boolean;
  right: boolean;
}

/** A cartridge: its chips, and how they are set up now. */
export interface CartridgeState {
  /** The program. */
  prg_rom: Uint8Array;
  /** Extra memory for the program, or empty. */
  prg_ram: Uint8Array;
  /** The shapes, or empty if the cartridge has memory for them instead. */
  chr_rom: Uint8Array;
  /** Memory for shapes, or empty. */
  chr_ram: Uint8Array;
  /** Whether a battery keeps `prg_ram` while the console is off. */
  battery: boolean;
  wiring: MirroringName;
  extra_screens: Uint8Array;
  board: BoardState;
  /** The latest switches, oldest first. */
  switches: Switch[];
  most_switches: number;
}

/** One of the cartridge's chips. */
export type ChipName = "ProgramRom" | "ProgramRam" | "PictureRom" | "PictureRam";

/** How the video chip's screens are arranged. */
export type MirroringName =
  | "Horizontal" | "Vertical" | "FirstOnly" | "SecondOnly" | "FourScreens" | "Chosen";

/** The switching chip on a cartridge's board, and its registers. */
export type BoardState =
  | { kind: "Nrom" }
  | ({ kind: "Mmc1" } & Mmc1State)
  | { kind: "Uxrom"; bank: number }
  | { kind: "Cnrom"; bank: number }
  | ({ kind: "Mmc3" } & Mmc3State)
  | { kind: "Axrom"; bank: number; second_screen: boolean }
  | { kind: "Gxrom"; program_bank: number; picture_bank: number }
  | { kind: "ColorDreams"; program_bank: number; picture_bank: number }
  | { kind: "Bnrom"; bank: number }
  | { kind: "Nina001"; program_bank: number; picture_banks: number[] }
  | { kind: "Camerica"; bank: number; second_screen: boolean | null }
  | ({ kind: "Dxrom" } & Namco108State)
  | ({ kind: "Mmc2" } & Mmc2State)
  | ({ kind: "Mmc4" } & Mmc2State)
  | ({ kind: "Txsrom" } & Mmc3State)
  | ({ kind: "Tqrom" } & Mmc3State)
  | ({ kind: "Mmc5" } & Mmc5State);

/** The MMC5. What a program told it comes first, and then what it has worked out from listening. */
export interface Mmc5State {
  /** The sizes of the program's pieces (`$5100`), from one of 32 KB for 0 to four of 8 KB for 3. */
  program_mode: number;
  /** The size of the pieces of shapes (`$5101`), from 8 KB for 0 to 1 KB for 3. */
  picture_mode: number;
  /** Memory can be written while these are 2 and 1 (`$5102` and `$5103`). */
  protect: number[];
  /** What its memory is for (`$5104`): a screen, colors and shapes for each tile, data, or data that stays. */
  extra_mode: number;
  /** Two bits for each of the four places (`$5105`): the console's two screens, its memory, or one tile. */
  screens: number;
  fill_tile: number;
  fill_colors: number;
  /** `$5113` to `$5117`. */
  program_banks: number[];
  /**
   * Where the banks of shapes begin, in pieces of 1 KB whatever size is in use (`$5120` to `$512B`): eight for sprites, and
   * four for the background while sprites are tall.
   */
  picture_banks: number[];
  /** The numbers a program stored for those, counted in the size that was in use then. */
  picture_numbers: number[];
  /** Whether a program chose one of those last four last. */
  background_last: boolean;
  high_bits: number;
  /** The line to interrupt at, or 0. */
  target: number;
  /** Whether it may. */
  enabled: boolean;
  /** Whether the line has come, and nobody has read that. */
  interrupting: boolean;
  /** The two numbers to multiply. */
  factors: number[];
  /** The part of the picture that is split off (`$5200`): bit 7 for on, bit 6 for the right side, and the column. */
  split: number;
  /** The line of its own picture that the split starts at (`$5201`). The lowest three bits should be as in the video chip's own scrolling. */
  split_scroll: number;
  /** Its bank of shapes, of 4 KB (`$5202`). */
  split_bank: number;
  /** The chip's own two pulses (`$5000` to `$5007`). `nes.cartridgeNotes` says what they play. */
  voices: VoiceState[];
  /** How many cycles ago the clock beat that fades and ends their notes. */
  beat_cycle: number;
  /** Where its recording would have the speaker (`$5011`). */
  level: number;
  /** Whether that follows what the program reads from `$8000` to `$BFFF` (`$5010`). */
  listens: boolean;
  /** Whether the end of a recording may interrupt. */
  end_interrupts: boolean;
  /** Whether one has ended, and nobody has read that. */
  ended: boolean;
  tall: boolean;
  /** Whether the video chip shows anything. */
  showing: boolean;
  /** Whether it thinks that a picture is being drawn. */
  drawing: boolean;
  /** The line it has counted to. */
  line: number;
  /** How many reads it has heard in that line. */
  reads: number;
  last_address: number;
  /** How often that was read in a row, if it is in a screen. */
  same: number;
  /** How many cycles ago that was. */
  quiet_for: number;
  /** Where on its screen the tile is that is being read, from the top left. */
  tile: number;
  /** The line of its own picture that the split is at. */
  split_line: number;
  /** The column and line of the split's picture that this tile is from, if it is in the split. */
  split_tile: [number, number] | null;
}

/** The MMC2, or the MMC4, which has the same registers. */
export interface Mmc2State {
  program_bank: number;
  /** The two banks of shapes for the left half, then the two for the right. */
  picture_banks: number[][];
  /** Whether the second of those two was picked last, for each half. */
  second: boolean[];
  mirroring: MirroringName | null;
}

export interface Namco108State {
  select: number;
  banks: number[];
}

export interface Mmc1State {
  received: number;
  count: number;
  control: number;
  picture_low: number;
  picture_high: number;
  program: number;
  last_write: number | null;
}

export interface Mmc3State {
  select: number;
  banks: number[];
  mirroring: MirroringName | null;
  ram_enabled: boolean;
  ram_protected: boolean;
  latch: number;
  counter: number;
  reload: boolean;
  enabled: boolean;
  interrupting: boolean;
  wire: boolean;
  low_since: number;
}

/** A stretch of addresses, and what is showing there. */
export interface BankWindow {
  start: number;
  /** How many bytes it shows. */
  size: number;
  /** The chip it shows part of. */
  chip: ChipName;
  /** Which piece of that chip, counting in pieces of this size from 0. */
  bank: number;
  /** Where that piece starts within the chip. */
  offset: number;
  /** Whether the board always shows this piece here, as it is set up now. */
  fixed: boolean;
}

/** A time when a window changed to show something else. */
export interface Switch {
  /** The value of `cpu.cycles` when it happened. */
  cycle: number;
  /** The address of the instruction that did it. */
  instruction: number;
  /** The bank that instruction is in, if there are several. */
  instruction_bank: number | null;
  /** The address it wrote to. */
  address: number;
  /** What it wrote there. */
  value: number;
  /** The bank that was showing before. */
  from: number;
  /** The chip that bank is on. Only on TQROM can it differ from the window's. */
  from_chip: ChipName;
  /** The window as it is now. */
  window: BankWindow;
}

/** What there is to say about one thing. Its text can have `code` and *titles* in it: see `spans`. */
export interface Entry {
  /** What links and lookups call it, such as `flag/z`. */
  id: string;
  /** The part of the text it is in, such as `Flags`. */
  subject: string;
  /** `LDA`, or `The stack`. */
  name: string;
  /** What the name is short for, or empty. */
  meaning: string;
  /** What it is, in a sentence or two. */
  short: string;
  /** The rest, a paragraph each. */
  more: string[];
  /** What the bits of a register do, the highest first. Empty if it isn't one. */
  bits: Bits[];
  /** The ids of other entries to read next. */
  see: string[];
  /** Part of a guide in `docs`, such as `debugging.md#breakpoints`, or empty. */
  guide: string;
  /** Things to run, and what has to come of them. */
  checks: string[];
  /** Pairs of instructions, the first of which takes a cycle less. */
  quicker: [string, string][];
  /** Where in a computer it is. Empty if it is nowhere in particular. */
  places: Place[];
}

/** Some addresses in a computer. */
export interface Place {
  /** `c64`, `nes` or `flat`. */
  computer: string;
  /** The name of one of its regions, or of a cartridge's board. */
  area: string;
  first: number;
  last: number;
  /** How far apart they are, such as 64 for a register that comes round again. */
  by: number;
}

/** One or several of a register's bits. */
export interface Bits {
  high: number;
  low: number;
  name: string;
  does: string;
}

/** What an instruction costs and changes. */
export interface Measured {
  bytes: number;
  /** Its cycles, at least. */
  fewest: number;
  /** Its cycles, at most. */
  most: number;
  /** Its cycles if it is a branch that jumps within its page. */
  jumps: number | null;
  /** The letters of the flags that it can change. */
  flags: string[];
  /** Its size and time in words. */
  cost: string;
  /** Its flags in words. */
  changes: string;
}

/** One of the ways to write an instruction. */
export interface Form {
  opcode: number;
  /** How it looks, such as `LDA $1234,X`. */
  example: string;
  undocumented: boolean;
  /** Null if it locks up the processor. */
  measured: Measured | null;
}

/** A piece of an entry's text that looks the same all through. */
export interface TextSpan {
  kind: "words" | "code" | "title";
  text: string;
}

/** Something to do on a running machine, in steps. */
export interface Lesson {
  id: string;
  title: string;
  /** The id of the program it is about. */
  program: string;
  /** The app's view to take it in. */
  view: string;
  /** About how long it takes. */
  minutes: number;
  /** Whether the program waits for the first step, or is already running. */
  startsPaused: boolean;
  /** What to say before the first step. */
  intro: LessonSpan[][];
  steps: LessonStep[];
}

/** One thing to do in a lesson. Its text is in paragraphs, and those are in pieces. */
export interface LessonStep {
  title: string;
  /** What to do. */
  task: LessonSpan[][];
  /** What it is about, by the app's names for things. The first matters most. */
  show: string[];
  /** Commands for a debugger that do it, in order. */
  commands: string[];
  /** What has to be so, all at the same time. For `new Attempt`. */
  done: string[];
  /** More help, to give one at a time to those who ask. */
  hints: LessonSpan[][];
  /** Whether letting the program run is all there is to do. */
  waits: boolean;
  /** What to say once it is done. */
  after: LessonSpan[][];
}

/** A piece of a lesson's text that looks the same all through. */
export type LessonSpan =
  | { kind: "words"; text: string }
  /** Something that the app shows, such as a button. */
  | { kind: "bold"; text: string }
  /** An instruction, or a name in the program. */
  | { kind: "code"; text: string }
  /** `to` starts from the folder that the lesson's file is in. */
  | { kind: "link"; text: string; to: string };

/** What only the app knows, for judging a step. */
export interface Now {
  /** Whether the machine runs by itself. */
  running: boolean;
  /** How fast it does or would, in clock cycles a second. */
  speed: number;
  /** How fast a real one is. */
  realSpeed: number;
}

/** Where something with a name is. */
export interface Spot {
  first: number;
  /** For a routine, this is its last instruction. */
  last: number;
  /** The bank that it is in, if others can show there. */
  bank?: number | null;
}
