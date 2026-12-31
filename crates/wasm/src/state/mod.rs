//! Every part of each computer as a plain JavaScript object, in both directions.
//!
//! The library knows nothing about JavaScript, so each of its structs is
//! described again here, field by field. That can't fall behind: turning an
//! object back into a struct needs every field, so adding one to the library
//! stops this from compiling until it is added here too.

mod c64;
mod nes;

pub use c64::{key, key_name, list_sprites, sid_notes};
pub use nes::{board, mirroring, notes, switches, windows};

use std::collections::VecDeque;

use emu6502_c64::machine::cpu::{
    BusCycle, Cpu, Current, Flags, Interrupt, Opcode, OtherAccess, Stage,
};
use emu6502_c64::machine::{
    Activity, Ahead, ChipFilter, Cut, Filter, Levels, RegisterWrite, Sound, MOST_VOICES,
};
use js_sys::{Array, Object, Reflect};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use wasm_bindgen::{JsCast, JsValue};

use crate::Line;

/// A machine whose parts can be read and replaced by name.
pub trait Parts: Clone {
    /// What to call it in messages.
    const NAME: &'static str;

    /// One part, by its field name.
    fn read(&self, part: &str) -> Option<JsValue>;

    /// Replace one part with an object that has every field.
    fn write(&mut self, part: &str, value: JsValue) -> Result<(), String>;

    /// Go on sharing whatever is still the same as it was in `before`.
    fn share_with(&mut self, _before: &Self) {}
}

/// Lists a machine's parts and how each one is converted.
macro_rules! parts {
    ($Machine:ident, $title:literal, { $($name:ident: $state:ident),+ $(,)? } $($more:item)*) => {
        impl Parts for $Machine {
            const NAME: &'static str = $title;

            fn read(&self, part: &str) -> Option<JsValue> {
                let $Machine { $($name),+ } = self;
                match part {
                    $(stringify!($name) => Some(
                        $state::serialize($name, &serializer()).expect("plain data converts"),
                    ),)+
                    _ => None,
                }
            }

            fn write(&mut self, part: &str, value: JsValue) -> Result<(), String> {
                let value = serde_wasm_bindgen::Deserializer::from(value);
                match part {
                    $(stringify!($name) => {
                        self.$name = $state::deserialize(value)
                            .map_err(|error| explain(part, error))?;
                    })+
                    _ => unreachable!("read() found it"),
                }
                Ok(())
            }

            $($more)*
        }
    };
}

/// Make the changes in an object such as `{ cpu: { a: 5 } }`, leaving
/// everything it doesn't mention alone. Either all of them happen or none do.
pub fn change<M: Parts>(machine: &mut M, changes: &JsValue) -> Result<(), String> {
    if !is_plain_object(changes) {
        return Err("expected an object such as { cpu: { a: 5 } }".into());
    }
    let mut changed = machine.clone();
    for part in keys(changes) {
        let name = part.as_string().unwrap_or_default();
        let mut value = changed
            .read(&name)
            .ok_or_else(|| format!("the {} has no \"{name}\"", M::NAME))?;
        let change = get(changes, &part);
        if is_plain_object(&value) {
            merge(&value, &change, &name)?;
        } else {
            value = change;
        }
        changed.write(&name, value)?;
    }
    changed.share_with(machine);
    *machine = changed;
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

/// A processor from an object with all of its fields.
pub fn read_cpu(value: JsValue) -> Result<Cpu, String> {
    let value = serde_wasm_bindgen::Deserializer::from(value);
    CpuState::deserialize(value).map_err(|error| explain("cpu", error))
}

fn serializer() -> serde_wasm_bindgen::Serializer {
    serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true)
}

fn explain(part: &str, error: serde_wasm_bindgen::Error) -> String {
    let message = error.to_string();
    let message = message.strip_prefix("Error: ").unwrap_or(&message);
    format!("{part}: {message}")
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

/// What the next instruction will do.
#[derive(Serialize)]
pub struct AheadState {
    instruction: Option<Line>,
    #[serde(with = "servicing")]
    interrupt: Option<Interrupt>,
    cycles: Vec<CycleState>,
    #[serde(with = "CpuState")]
    cpu: Cpu,
    takes_branch: Option<bool>,
}

impl From<Ahead> for AheadState {
    fn from(ahead: Ahead) -> Self {
        Self {
            takes_branch: ahead.takes_branch(),
            instruction: ahead.instruction.map(Line::from),
            interrupt: ahead.interrupt,
            cycles: ahead.cycles.iter().map(CycleState::from).collect(),
            cpu: ahead.cpu,
        }
    }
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

#[derive(Serialize, Deserialize)]
#[serde(remote = "Sound")]
struct SoundState {
    enabled: bool,
    rate: u32,
    clock: u32,
    #[serde(with = "samples")]
    samples: VecDeque<i16>,
    limit: usize,
    muted: [bool; MOST_VOICES],
    recent: VecDeque<Levels>,
    recent_limit: usize,
    #[serde(with = "filters")]
    filters: Vec<Filter>,
    #[serde(with = "ChipFilterState")]
    chip_filter: ChipFilter,
    heard: Option<(Levels, [bool; MOST_VOICES])>,
    level: i32,
    progress: u64,
    wave: i64,
    coming: [i64; 16],
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ChipFilter")]
struct ChipFilterState {
    low: i64,
    middle: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Filter")]
struct FilterState {
    #[serde(with = "CutName")]
    cuts: Cut,
    hertz: u32,
    smooth: i32,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cut")]
enum CutName {
    Below,
    Above,
}

/// Telling a chip something.
#[derive(Serialize, Deserialize)]
#[serde(remote = "RegisterWrite")]
struct RegisterWriteState {
    cycle: u64,
    instruction: Option<u16>,
    instruction_bank: Option<u16>,
    address: u16,
    value: u8,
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

    pub fn serialize<S: Serializer>(recent: &VecDeque<BusCycle>, to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(recent.iter().map(CycleState::from))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<VecDeque<BusCycle>, D::Error> {
        let cycles = Vec::<CycleState>::deserialize(from)?;
        Ok(cycles.into_iter().map(BusCycle::from).collect())
    }
}

/// What a machine has played, as an `Int16Array`.
mod samples {
    use super::*;
    use js_sys::Int16Array;
    use serde::de::Error;
    use serde_wasm_bindgen::preserve;

    pub fn serialize<S: Serializer>(samples: &VecDeque<i16>, to: S) -> Result<S::Ok, S::Error> {
        let samples: Vec<i16> = samples.iter().copied().collect();
        preserve::serialize(&Int16Array::from(&samples[..]), to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<VecDeque<i16>, D::Error> {
        let samples: Int16Array = preserve::deserialize(from)
            .map_err(|_| D::Error::custom("expected an Int16Array of samples"))?;
        Ok(samples.to_vec().into())
    }
}

/// Makes a module that converts a list of any length.
macro_rules! list {
    ($module:ident, $type:ident, $state:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $type);

            pub fn serialize<'a, S: Serializer>(
                list: impl IntoIterator<Item = &'a $type>,
                to: S,
            ) -> Result<S::Ok, S::Error> {
                to.collect_seq(list.into_iter().cloned().map(Wrapped))
            }

            pub fn deserialize<'de, D: Deserializer<'de>, List: FromIterator<$type>>(
                from: D,
            ) -> Result<List, D::Error> {
                let list = Vec::<Wrapped>::deserialize(from)?;
                Ok(list.into_iter().map(|wrapped| wrapped.0).collect())
            }
        }
    };
}

/// A value that is plain data already.
mod plain {
    use super::*;

    pub fn serialize<T: Serialize, S: Serializer>(value: &T, to: S) -> Result<S::Ok, S::Error> {
        value.serialize(to)
    }

    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        from: D,
    ) -> Result<T, D::Error> {
        T::deserialize(from)
    }
}

list!(filters, Filter, "FilterState");
list!(register_writes, RegisterWrite, "RegisterWriteState");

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

/// Makes a module that converts a list with a set length.
macro_rules! row {
    ($module:ident, $Type:ident, $state:literal, $count:literal) => {
        mod $module {
            use super::*;

            #[derive(Serialize, Deserialize)]
            struct Wrapped(#[serde(with = $state)] $Type);

            pub fn serialize<S: Serializer>(
                row: &[$Type; $count],
                to: S,
            ) -> Result<S::Ok, S::Error> {
                row.clone().map(Wrapped).serialize(to)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(
                from: D,
            ) -> Result<[$Type; $count], D::Error> {
                Ok(<[Wrapped; $count]>::deserialize(from)?.map(|wrapped| wrapped.0))
            }
        }
    };
}

use {optional, parts, row};
