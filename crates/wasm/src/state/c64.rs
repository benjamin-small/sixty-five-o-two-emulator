//! The parts of the C64.

use emu6502_c64::{
    Cell, Cia, Clock, Joystick, Key, Keyboard, LineCycle, ProcessorPort, Purpose, Roms, Sid,
    Sprite, SpriteShown, Time, Timer, Vic, VideoRead, C64, CYCLES_PER_LINE, HEIGHT, WIDTH,
};

use emu6502_c64::sid::{Envelope, Stage, Voice};

use super::*;

parts!(C64, "C64", {
    cpu: CpuState,
    ram: ram,
    color_memory: serde_bytes,
    port: PortState,
    vic: VicState,
    sid: SidState,
    cia1: CiaState,
    cia2: CiaState,
    keyboard: KeyboardState,
    joystick1: JoystickState,
    joystick2: JoystickState,
    roms: RomFiles,
    sound: SoundState,
    activity: ActivityState,
    instruction: plain,
});

/// What each voice plays, or why it is silent.
pub fn sid_notes(sid: &Sid) -> JsValue {
    #[derive(Default, Serialize)]
    struct NoteState {
        hertz: Option<f32>,
        level: u8,
        stage: Option<String>,
        holds_at: u8,
        holds: bool,
        silent: Option<String>,
    }
    let notes = (0..sid.voices.len()).map(|voice| match sid.note(voice) {
        Ok(note) => NoteState {
            hertz: note.hertz,
            level: note.level,
            stage: Some(format!("{:?}", note.stage)),
            holds_at: note.holds_at,
            holds: note.holds,
            silent: None,
        },
        Err(why) => NoteState {
            silent: Some(format!("{why:?}")),
            ..Default::default()
        },
    });
    to_js(&notes.collect::<Vec<_>>())
}

/// The key with a name such as `"Space"`.
pub fn key(name: &str) -> Result<Key, String> {
    let value = serde_wasm_bindgen::Deserializer::from(JsValue::from_str(name));
    KeyName::deserialize(value).map_err(|_| format!("there is no key called \"{name}\""))
}

/// The name of a key.
pub fn key_name(key: Key) -> JsValue {
    KeyName::serialize(&key, &serializer()).expect("a name converts")
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ProcessorPort")]
struct PortState {
    direction: u8,
    data: u8,
    held: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Vic")]
struct VicState {
    #[serde(with = "serde_bytes")]
    registers: [u8; 64],
    line: u16,
    cycle: u8,
    frame: u64,
    last_text_frame: Option<u64>,
    last_bitmap_frame: Option<u64>,
    bitmap_rows: [bool; 25],
    interrupts: u8,
    line_matched: bool,
    screen_enabled: bool,
    bad_line: bool,
    bus_requested: u8,
    displaying: bool,
    position: u16,
    row_start: u16,
    character_line: u8,
    column: u8,
    #[serde(with = "serde_bytes")]
    row_characters: [u8; 40],
    #[serde(with = "serde_bytes")]
    row_colors: [u8; 40],
    missed_color: Option<u8>,
    #[serde(with = "fetched")]
    fetched: [Option<Cell>; 2],
    scroll_right: u8,
    #[serde(with = "CellState")]
    drawing: Cell,
    color_bits: u8,
    second_of_pair: bool,
    border: bool,
    vertical_border: bool,
    bottom_reached: bool,
    #[serde(with = "sprites")]
    sprites: [Sprite; 8],
    missed_byte: Option<(u8, u8)>,
    touched_sprites: u8,
    touched_picture: u8,
    #[serde(with = "serde_bytes")]
    last_registers: [u8; 64],
    refresh: u8,
    last_read: u8,
    #[serde(with = "picture")]
    picture: Vec<u8>,
    #[serde(with = "line_cycles")]
    line_cycles: [LineCycle; CYCLES_PER_LINE as usize],
    #[serde(with = "sprites_shown")]
    sprites_shown: Vec<SpriteShown>,
    #[serde(with = "sprites_shown")]
    last_sprites_shown: Vec<SpriteShown>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "LineCycle")]
struct LineCycleState {
    #[serde(with = "VideoReadState")]
    first: VideoRead,
    #[serde(with = "video_read")]
    second: Option<VideoRead>,
    asked_to_wait: bool,
    waited: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "VideoRead")]
struct VideoReadState {
    #[serde(with = "PurposeName")]
    purpose: Purpose,
    sprite: Option<u8>,
    address: u16,
    value: u8,
    from_character_rom: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Purpose")]
enum PurposeName {
    Nothing,
    Refresh,
    Character,
    BitmapColors,
    Dots,
    SpritePointer,
    SpriteShape,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SpriteShown")]
struct SpriteShownState {
    number: u8,
    x: u16,
    line: u16,
    lines: u8,
    address: u16,
    #[serde(with = "serde_bytes")]
    shape: [u8; 63],
    colors: [u8; 3],
    multicolor: bool,
    wide: bool,
    tall: bool,
    behind: bool,
    seen: bool,
    touched_sprites: u8,
    touched_picture: bool,
    begun: bool,
    changed: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cell")]
struct CellState {
    pixels: u8,
    character: u8,
    color: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Sprite")]
struct SpriteState {
    fetching: bool,
    showing: bool,
    row_start: u8,
    position: u8,
    next_row: bool,
    pointer: u8,
    fetched: [u8; 3],
    pixels: u32,
    pixels_left: u8,
    drawing: bool,
    held: bool,
    color_bits: u8,
    second_of_wide: bool,
    second_of_pair: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Sid")]
struct SidState {
    #[serde(with = "serde_bytes")]
    registers: [u8; 32],
    #[serde(with = "voices")]
    voices: [Voice; 3],
    bus: u8,
    bus_stays: u16,
    #[serde(with = "register_writes")]
    writes: VecDeque<RegisterWrite>,
    most_writes: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Voice")]
struct VoiceState {
    phase: u32,
    pulse_is_high: bool,
    wave: u16,
    wave_stays: u32,
    noise: u32,
    noise_moving: u8,
    held_at_start: u32,
    #[serde(with = "EnvelopeState")]
    envelope: Envelope,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Envelope")]
struct EnvelopeState {
    level: u8,
    shown: u8,
    #[serde(with = "StageName")]
    stage: Stage,
    #[serde(with = "StageName")]
    rate: Stage,
    timer: u16,
    slowed_by: u8,
    slowed: u8,
    ended: bool,
    held: bool,
    held_for: u8,
    acts_in: u8,
    steps_in: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Stage")]
enum StageName {
    Attack,
    Decay,
    Release,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cia")]
struct CiaState {
    port_a: u8,
    port_b: u8,
    direction_a: u8,
    direction_b: u8,
    #[serde(with = "TimerState")]
    timer_a: Timer,
    #[serde(with = "TimerState")]
    timer_b: Timer,
    #[serde(with = "ClockState")]
    clock: Clock,
    serial: u8,
    events: u8,
    enabled: u8,
    interrupt_due: [bool; 2],
    interrupting: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Timer")]
struct TimerState {
    counter: u16,
    latch: u16,
    control: u8,
    feeding: bool,
    counting: [bool; 4],
    loading: [bool; 3],
    was_one_shot: bool,
    toggle: bool,
    pulse: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Clock")]
struct ClockState {
    #[serde(with = "TimeState")]
    time: Time,
    #[serde(with = "TimeState")]
    alarm: Time,
    #[serde(with = "frozen")]
    frozen: Option<Time>,
    stopped: bool,
    swings: u8,
    progress: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Time")]
struct TimeState {
    tenths: u8,
    seconds: u8,
    minutes: u8,
    hours: u8,
}

// Everything around the chips

#[derive(Serialize, Deserialize)]
#[serde(remote = "Keyboard")]
struct KeyboardState {
    columns: [u8; 8],
    restore: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Joystick")]
struct JoystickState {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    fire: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Roms")]
struct RomFiles {
    #[serde(with = "serde_bytes")]
    kernal: Option<Vec<u8>>,
    #[serde(with = "serde_bytes")]
    basic: Option<Vec<u8>>,
    #[serde(with = "serde_bytes")]
    characters: Option<Vec<u8>>,
}

#[rustfmt::skip]
#[derive(Serialize, Deserialize)]
#[serde(remote = "Key")]
enum KeyName {
    Delete, Return, CursorRight, F7, F1, F3, F5, CursorDown,
    Three, W, A, Four, Z, S, E, LeftShift,
    Five, R, D, Six, C, F, T, X,
    Seven, Y, G, Eight, B, H, U, V,
    Nine, I, J, Zero, M, K, O, N,
    Plus, P, L, Minus, Period, Colon, At, Comma,
    Pound, Asterisk, Semicolon, Home, RightShift, Equals, UpArrow, Slash,
    One, LeftArrow, Control, Two, Space, Commodore, Q, RunStop,
    Restore,
}

// Fields that need a little help

/// All of memory.
mod ram {
    use super::*;

    pub fn serialize<S: Serializer>(ram: &[u8; 0x10000], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(ram)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Box<[u8; 0x10000]>, D::Error> {
        let bytes: Vec<u8> = serde_bytes::deserialize(from)?;
        exactly(&bytes, 0x10000)?;
        Ok(bytes.into_boxed_slice().try_into().expect("just checked"))
    }
}

/// The video chip's picture.
mod picture {
    use super::*;

    pub fn serialize<S: Serializer>(picture: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(picture)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
        let bytes: Vec<u8> = serde_bytes::deserialize(from)?;
        exactly(&bytes, WIDTH * HEIGHT)?;
        Ok(bytes)
    }
}

row!(voices, Voice, "VoiceState", 3);
optional!(frozen, Time, "TimeState");
optional!(video_read, VideoRead, "VideoReadState");

/// The two characters waiting to be drawn.
mod fetched {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Wrapped(#[serde(with = "CellState")] Cell);

    pub fn serialize<S: Serializer>(cells: &[Option<Cell>; 2], to: S) -> Result<S::Ok, S::Error> {
        cells.map(|cell| cell.map(Wrapped)).serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<[Option<Cell>; 2], D::Error> {
        let cells = <[Option<Wrapped>; 2]>::deserialize(from)?;
        Ok(cells.map(|cell| cell.map(|wrapped| wrapped.0)))
    }
}

/// All eight sprites.
mod sprites {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Wrapped(#[serde(with = "SpriteState")] Sprite);

    pub fn serialize<S: Serializer>(sprites: &[Sprite; 8], to: S) -> Result<S::Ok, S::Error> {
        sprites.map(Wrapped).serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<[Sprite; 8], D::Error> {
        Ok(<[Wrapped; 8]>::deserialize(from)?.map(|wrapped| wrapped.0))
    }
}

/// What the chip did on each cycle of a line.
mod line_cycles {
    use super::*;
    use serde::de::Error;

    #[derive(Serialize, Deserialize)]
    struct Wrapped(#[serde(with = "LineCycleState")] LineCycle);

    type Cycles = [LineCycle; CYCLES_PER_LINE as usize];

    pub fn serialize<S: Serializer>(cycles: &Cycles, to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(cycles.iter().copied().map(Wrapped))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Cycles, D::Error> {
        let cycles = Vec::<Wrapped>::deserialize(from)?;
        let count = cycles.len();
        let cycles: Vec<LineCycle> = cycles.into_iter().map(|wrapped| wrapped.0).collect();
        cycles.try_into().map_err(|_| {
            D::Error::custom(format!("expected {CYCLES_PER_LINE} cycles, not {count}"))
        })
    }
}

/// Each time a sprite was shown.
mod sprites_shown {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Wrapped(#[serde(with = "SpriteShownState")] SpriteShown);

    pub fn serialize<S: Serializer>(shown: &[SpriteShown], to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(shown.iter().copied().map(Wrapped))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<SpriteShown>, D::Error> {
        let shown = Vec::<Wrapped>::deserialize(from)?;
        Ok(shown.into_iter().map(|wrapped| wrapped.0).collect())
    }
}

/// A list of sprites as a JavaScript value.
pub fn list_sprites<'a>(shown: impl Iterator<Item = &'a SpriteShown>) -> JsValue {
    let shown: Vec<SpriteShown> = shown.copied().collect();
    sprites_shown::serialize(&shown, &serializer()).expect("plain data converts")
}
