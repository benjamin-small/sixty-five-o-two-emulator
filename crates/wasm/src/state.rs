//! Every part of the C64 as a plain JavaScript object, in both directions.
//!
//! The library knows nothing about JavaScript, so each of its structs is
//! described again here, field by field. That can't fall behind: turning an
//! object back into a struct needs every field, so adding one to the library
//! stops this from compiling until it is added here too.

use emu6502_c64::machine::cpu::{
    BusCycle, Cpu, Current, Flags, Interrupt, Opcode, OtherAccess, Stage,
};
use emu6502_c64::machine::Activity;
use emu6502_c64::{
    Cell, Cia, Clock, Joystick, Key, Keyboard, ProcessorPort, Roms, Sid, Time, Timer, Unsupported,
    Vic, C64,
};
use js_sys::{Array, Object, Reflect};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use wasm_bindgen::{JsCast, JsValue};

/// Lists the C64's parts and how each one is converted.
macro_rules! parts {
    ($($name:ident: $state:ident),+ $(,)?) => {
        /// One part of the C64, by its field name.
        pub fn read(c64: &C64, part: &str) -> Option<JsValue> {
            let C64 { $($name),+ } = c64;
            match part {
                $(stringify!($name) => Some(
                    $state::serialize($name, &serializer()).expect("plain data converts"),
                ),)+
                _ => None,
            }
        }

        /// Replace one part of the C64 with an object that has every field.
        fn write(c64: &mut C64, part: &str, value: JsValue) -> Result<(), String> {
            let value = serde_wasm_bindgen::Deserializer::from(value);
            match part {
                $(stringify!($name) => {
                    c64.$name = $state::deserialize(value).map_err(|error| explain(part, error))?;
                })+
                _ => unreachable!("read() found it"),
            }
            Ok(())
        }
    };
}

parts! {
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
    unsupported: UnsupportedState,
    activity: ActivityState,
}

/// Make the changes in an object such as `{ cpu: { a: 5 } }`, leaving
/// everything it doesn't mention alone. Either all of them happen or none do.
pub fn change(c64: &mut C64, changes: &JsValue) -> Result<(), String> {
    if !is_plain_object(changes) {
        return Err("expected an object such as { cpu: { a: 5 } }".into());
    }
    let mut changed = c64.clone();
    for part in keys(changes) {
        let name = part.as_string().unwrap_or_default();
        let mut value =
            read(&changed, &name).ok_or_else(|| format!("the C64 has no \"{name}\""))?;
        let change = get(changes, &part);
        if is_plain_object(&value) {
            merge(&value, &change, &name)?;
        } else {
            value = change;
        }
        write(&mut changed, &name, value)?;
    }
    *c64 = changed;
    Ok(())
}

/// Copy the values in `changes` over those in `target`.
fn merge(target: &JsValue, changes: &JsValue, path: &str) -> Result<(), String> {
    if !is_plain_object(changes) {
        return Err(format!("{path}: expected an object"));
    }
    for key in keys(changes) {
        let name = key.as_string().unwrap_or_default();
        // A misspelled name would otherwise do nothing, and say nothing.
        if !keys(target).includes(&key, 0) {
            return Err(format!("{path} has no \"{name}\""));
        }
        let (old, new) = (get(target, &key), get(changes, &key));
        if is_plain_object(&old) && is_plain_object(&new) {
            merge(&old, &new, &format!("{path}.{name}"))?;
        } else {
            Reflect::set(target, &key, &new).map_err(|_| format!("{path}: cannot set {name}"))?;
        }
    }
    Ok(())
}

/// The names of an object's fields.
pub fn keys(object: &JsValue) -> Array {
    let object: &Object = object.unchecked_ref();
    Object::keys(object).unchecked_into()
}

pub fn get(object: &JsValue, key: &JsValue) -> JsValue {
    Reflect::get(object, key).unwrap_or(JsValue::UNDEFINED)
}

/// Whether a value is a set of named fields, rather than a list or a number.
pub fn is_plain_object(value: &JsValue) -> bool {
    value.is_object() && !Array::is_array(value) && !js_sys::ArrayBuffer::is_view(value)
}

/// Turn plain data into a JavaScript value. A missing value becomes `null`.
pub fn to_js(value: &impl Serialize) -> JsValue {
    value.serialize(&serializer()).expect("plain data converts")
}

fn serializer() -> serde_wasm_bindgen::Serializer {
    serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true)
}

fn explain(part: &str, error: serde_wasm_bindgen::Error) -> String {
    let message = error.to_string();
    let message = message.strip_prefix("Error: ").unwrap_or(&message);
    format!("{part}: {message}")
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

// The processor

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cpu")]
struct CpuState {
    a: u8,
    x: u8,
    y: u8,
    sp: u8,
    pc: u16,
    #[serde(with = "FlagsState")]
    flags: Flags,
    #[serde(with = "CurrentState")]
    current: Current,
    irq: bool,
    nmi: bool,
    rdy: bool,
    nmi_pending: bool,
    nmi_previous: bool,
    interrupt_due: bool,
    interrupt_due_at_branch: bool,
    has_decimal: bool,
    cycles: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Flags")]
struct FlagsState {
    negative: bool,
    overflow: bool,
    decimal: bool,
    interrupt_disable: bool,
    zero: bool,
    carry: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Current")]
struct CurrentState {
    #[serde(with = "StageName")]
    stage: Stage,
    #[serde(with = "opcode")]
    opcode: Opcode,
    cycle: u8,
    address: u16,
    base: u16,
    pointer: u16,
    value: u8,
    #[serde(with = "servicing")]
    servicing: Option<Interrupt>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Interrupt")]
enum InterruptName {
    Reset,
    Nmi,
    Irq,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Stage")]
enum StageName {
    FetchOpcode,
    DiscardNext,
    Immediate,
    AddressLow,
    AddressHigh,
    IndexZeroPage,
    PointerAddress,
    IndexPointer,
    PointerLow,
    PointerHigh,
    FixPage,
    Read,
    WriteBack,
    Write,
    BranchOffset,
    BranchTaken,
    BranchFixPage,
    StackPeek,
    Push,
    Pull,
    PushPcHigh,
    PushPcLow,
    PushStatus,
    PullStatus,
    PullPcLow,
    PullPcHigh,
    FinishReturn,
    VectorLow,
    VectorHigh,
    Jammed,
}

/// An opcode's byte decides everything else about it, so only the byte is read
/// back. The rest is for showing to people.
mod opcode {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct OpcodeState {
        byte: u8,
        #[serde(skip_deserializing)]
        mnemonic: String,
        #[serde(skip_deserializing)]
        mode: String,
        #[serde(skip_deserializing)]
        undocumented: bool,
    }

    pub fn serialize<S: Serializer>(opcode: &Opcode, to: S) -> Result<S::Ok, S::Error> {
        let Opcode {
            byte,
            mnemonic,
            mode,
            undocumented,
        } = *opcode;
        OpcodeState {
            byte,
            mnemonic: mnemonic.name().into(),
            mode: format!("{mode:?}"),
            undocumented,
        }
        .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Opcode, D::Error> {
        Ok(Opcode::decode(OpcodeState::deserialize(from)?.byte))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "OtherAccess")]
struct OtherState {
    address: u16,
    value: u8,
    is_write: bool,
}

/// One clock cycle, with a plain description of what it was for.
#[derive(Serialize, Deserialize)]
pub struct CycleState {
    cycle: u64,
    address: u16,
    value: u8,
    is_write: bool,
    #[serde(with = "StageName")]
    stage: Stage,
    stalled: bool,
    is_opcode_fetch: bool,
    #[serde(with = "other")]
    other: Option<OtherAccess>,
    #[serde(skip_deserializing)]
    purpose: &'static str,
}

impl From<&BusCycle> for CycleState {
    fn from(cycle: &BusCycle) -> Self {
        let BusCycle {
            cycle,
            address,
            value,
            is_write,
            stage,
            stalled,
            is_opcode_fetch,
            other,
        } = *cycle;
        Self {
            cycle,
            address,
            value,
            is_write,
            stage,
            stalled,
            is_opcode_fetch,
            other,
            purpose: stage.describe(),
        }
    }
}

impl From<CycleState> for BusCycle {
    fn from(state: CycleState) -> Self {
        BusCycle {
            cycle: state.cycle,
            address: state.address,
            value: state.value,
            is_write: state.is_write,
            stage: state.stage,
            stalled: state.stalled,
            is_opcode_fetch: state.is_opcode_fetch,
            other: state.other,
        }
    }
}

// The other chips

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
    #[serde(with = "fetched")]
    fetched: [Option<Cell>; 2],
    scroll_right: u8,
    #[serde(with = "CellState")]
    drawing: Cell,
    color_bits: u8,
    second_of_pair: bool,
    border: bool,
    vertical_border: bool,
    #[serde(with = "serde_bytes")]
    last_registers: [u8; 64],
    last_read: u8,
    #[serde(with = "picture")]
    picture: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cell")]
struct CellState {
    pixels: u8,
    character: u8,
    color: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Sid")]
struct SidState {
    #[serde(with = "serde_bytes")]
    registers: [u8; 32],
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

#[derive(Serialize, Deserialize)]
#[serde(remote = "Unsupported")]
struct UnsupportedState {
    sprites: bool,
    bitmap: bool,
    sound: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Activity")]
struct ActivityState {
    enabled: bool,
    #[serde(with = "counts")]
    reads: Vec<u32>,
    #[serde(with = "counts")]
    writes: Vec<u32>,
    #[serde(with = "counts")]
    fetches: Vec<u32>,
    #[serde(with = "recent")]
    recent: std::collections::VecDeque<BusCycle>,
    recent_limit: usize,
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

/// Reads a list that must have an exact length.
fn exactly<E: serde::de::Error>(bytes: &[u8], len: usize) -> Result<(), E> {
    if bytes.len() == len {
        Ok(())
    } else {
        let actual = bytes.len();
        Err(E::custom(format!("expected {len} bytes, not {actual}")))
    }
}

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
        exactly(&bytes, emu6502_c64::WIDTH * emu6502_c64::HEIGHT)?;
        Ok(bytes)
    }
}

/// Counts for each address, as a `Uint32Array`.
mod counts {
    use super::*;
    use js_sys::Uint32Array;
    use serde::de::Error;
    use serde_wasm_bindgen::preserve;

    pub fn serialize<S: Serializer>(counts: &[u32], to: S) -> Result<S::Ok, S::Error> {
        preserve::serialize(&Uint32Array::from(counts), to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u32>, D::Error> {
        let counts: Uint32Array = preserve::deserialize(from)
            .map_err(|_| D::Error::custom("expected a Uint32Array of 65536 counts"))?;
        match counts.length() {
            0x10000 => Ok(counts.to_vec()),
            len => Err(D::Error::custom(format!(
                "expected 65536 counts, not {len}"
            ))),
        }
    }
}

/// The latest bus cycles.
mod recent {
    use super::*;
    use std::collections::VecDeque;

    pub fn serialize<S: Serializer>(recent: &VecDeque<BusCycle>, to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(recent.iter().map(CycleState::from))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<VecDeque<BusCycle>, D::Error> {
        let cycles = Vec::<CycleState>::deserialize(from)?;
        Ok(cycles.into_iter().map(BusCycle::from).collect())
    }
}

/// Makes a module that converts a value that may be missing.
macro_rules! optional {
    ($module:ident, $type:ident, $state:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $type);

            pub fn serialize<S: Serializer>(
                value: &Option<$type>,
                to: S,
            ) -> Result<S::Ok, S::Error> {
                value.map(Wrapped).serialize(to)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(
                from: D,
            ) -> Result<Option<$type>, D::Error> {
                Ok(Option::<Wrapped>::deserialize(from)?.map(|wrapped| wrapped.0))
            }
        }
    };
}

optional!(servicing, Interrupt, "InterruptName");
optional!(other, OtherAccess, "OtherState");
optional!(frozen, Time, "TimeState");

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
