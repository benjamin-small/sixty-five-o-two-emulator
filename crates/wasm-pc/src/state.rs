//! Every part of the PC as a plain JavaScript object, in both directions.
//!
//! As in the package for the C64 and the NES, each struct is described again, field by field, and
//! a new field in the library stops this from compiling until it is here too.

use std::collections::VecDeque;

use emu6502_js::{exactly, parts, row, Parts};
use emu6502_pc::video::{Chosen, Register, PLANE};
use emu6502_pc::x86::{Cpu, Flags, Page, Rights, Segment, Table};
use emu6502_pc::{Channel, Interrupts, Key, Keyboard, Pages, Pc, Setup, Timer, Video};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// This package, for [`Parts`].
pub struct Package;

/// The parts that are objects. Memory, the files and what DOS keeps have methods of their own.
impl Parts<Package> for Pc {
    const NAME: &'static str = "PC";

    fn read(&self, part: &str) -> Option<wasm_bindgen::JsValue> {
        Chips::read(&Chips::of(self), part)
    }

    fn write(&mut self, part: &str, value: wasm_bindgen::JsValue) -> Result<(), String> {
        let mut chips = Chips::of(self);
        chips.write(part, value)?;
        let Chips {
            cpu,
            video,
            timer,
            interrupts,
            keyboard,
        } = chips;
        self.cpu = cpu;
        self.video = video;
        self.timer = timer;
        self.interrupts = interrupts;
        self.keyboard = keyboard;
        Ok(())
    }
}

/// Just those parts. Copies are cheap, as they share the card's memory.
#[derive(Clone)]
struct Chips {
    cpu: Cpu,
    video: Video,
    timer: Timer,
    interrupts: Interrupts,
    keyboard: Keyboard,
}

impl Chips {
    fn of(pc: &Pc) -> Self {
        Self {
            cpu: pc.cpu.clone(),
            video: pc.video.clone(),
            timer: pc.timer.clone(),
            interrupts: pc.interrupts.clone(),
            keyboard: pc.keyboard.clone(),
        }
    }
}

parts!(Chips, "PC", {
    cpu: processor,
    video: VideoState,
    timer: TimerState,
    interrupts: InterruptsState,
    keyboard: KeyboardState,
});

/// The processor, with a name for each register.
mod processor {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct CpuState {
        eax: u32,
        ebx: u32,
        ecx: u32,
        edx: u32,
        esi: u32,
        edi: u32,
        ebp: u32,
        esp: u32,
        eip: u32,
        segments: Segments,
        flags: FlagsState,
        control: [u32; 4],
        debug: [u32; 8],
        test: [u32; 2],
        #[serde(with = "TableState")]
        segment_table: Table,
        #[serde(with = "TableState")]
        interrupt_table: Table,
        local_table: SegmentItem,
        task: SegmentItem,
        pages: Vec<PageState>,
        halted: bool,
        holds_interrupts: bool,
        ticks: u64,
        instructions: u64,
    }

    #[derive(Serialize, Deserialize)]
    struct Segments {
        cs: SegmentItem,
        ds: SegmentItem,
        es: SegmentItem,
        ss: SegmentItem,
        fs: SegmentItem,
        gs: SegmentItem,
    }

    /// A page that the processor remembers. The others aren't in the list.
    #[derive(Serialize, Deserialize)]
    struct PageState {
        linear: u32,
        physical: u32,
    }

    #[derive(Serialize, Deserialize)]
    struct SegmentItem(#[serde(with = "SegmentState")] Segment);

    /// The flags by what they mean, and all of them as the one number that programs push.
    #[derive(Serialize, Deserialize)]
    struct FlagsState {
        carry: bool,
        parity: bool,
        half_carry: bool,
        zero: bool,
        sign: bool,
        trap: bool,
        interrupts: bool,
        down: bool,
        overflow: bool,
        /// The rest, such as those that only matter in protected mode.
        others: u32,
    }

    /// The bits of those, in the same order.
    const BITS: [u32; 9] = [0, 2, 4, 6, 7, 8, 9, 10, 11];
    const NAMED: u32 = 0b1111_1101_0101;

    impl From<Flags> for FlagsState {
        fn from(flags: Flags) -> Self {
            let bits = flags.to_bits();
            let [carry, parity, half_carry, zero, sign, trap, interrupts, down, overflow] =
                BITS.map(|bit| bits >> bit & 1 == 1);
            Self {
                carry,
                parity,
                half_carry,
                zero,
                sign,
                trap,
                interrupts,
                down,
                overflow,
                others: bits & !NAMED,
            }
        }
    }

    impl From<FlagsState> for Flags {
        fn from(state: FlagsState) -> Self {
            let FlagsState {
                carry,
                parity,
                half_carry,
                zero,
                sign,
                trap,
                interrupts,
                down,
                overflow,
                others,
            } = state;
            let named = [
                carry, parity, half_carry, zero, sign, trap, interrupts, down, overflow,
            ];
            let bits = BITS.iter().zip(named).map(|(bit, on)| (on as u32) << bit);
            Flags::from_bits(others & !NAMED | bits.sum::<u32>())
        }
    }

    pub fn serialize<S: Serializer>(cpu: &Cpu, to: S) -> Result<S::Ok, S::Error> {
        let Cpu {
            registers: [eax, ecx, edx, ebx, esp, ebp, esi, edi],
            ip,
            segments,
            flags,
            control,
            debug,
            test,
            segment_table,
            interrupt_table,
            local_table,
            task,
            pages,
            halted,
            holds_interrupts,
            ticks,
            instructions,
        } = cpu.clone();
        let [es, cs, ss, ds, fs, gs] = segments.map(SegmentItem);
        CpuState {
            eax,
            ebx,
            ecx,
            edx,
            esi,
            edi,
            ebp,
            esp,
            eip: ip,
            segments: Segments {
                cs,
                ds,
                es,
                ss,
                fs,
                gs,
            },
            flags: flags.into(),
            control,
            debug,
            test,
            segment_table,
            interrupt_table,
            local_table: SegmentItem(local_table),
            task: SegmentItem(task),
            pages: pages
                .iter()
                .filter(|page| **page != Page::default())
                .map(|&Page { linear, physical }| PageState { linear, physical })
                .collect(),
            halted,
            holds_interrupts,
            ticks,
            instructions,
        }
        .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Cpu, D::Error> {
        let state = CpuState::deserialize(from)?;
        let Segments {
            cs,
            ds,
            es,
            ss,
            fs,
            gs,
        } = state.segments;
        let mut pages = [Page::default(); 256];
        for PageState { linear, physical } in state.pages {
            pages[(linear >> 12) as usize % pages.len()] = Page { linear, physical };
        }
        Ok(Cpu {
            registers: [
                state.eax, state.ecx, state.edx, state.ebx, state.esp, state.ebp, state.esi,
                state.edi,
            ],
            ip: state.eip,
            segments: [es, cs, ss, ds, fs, gs].map(|segment| segment.0),
            flags: state.flags.into(),
            control: state.control,
            debug: state.debug,
            test: state.test,
            segment_table: state.segment_table,
            interrupt_table: state.interrupt_table,
            local_table: state.local_table.0,
            task: state.task.0,
            pages,
            halted: state.halted,
            holds_interrupts: state.holds_interrupts,
            ticks: state.ticks,
            instructions: state.instructions,
        })
    }
}
pub use processor::serialize as serialize_cpu;

#[derive(Serialize, Deserialize)]
#[serde(remote = "Segment")]
struct SegmentState {
    selector: u16,
    base: u32,
    limit: u32,
    #[serde(with = "RightsState")]
    rights: Rights,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Rights")]
struct RightsState(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "Table")]
struct TableState {
    base: u32,
    limit: u16,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Video")]
struct VideoState {
    #[serde(with = "planes")]
    planes: Pages,
    latches: [u8; 4],
    general: u8,
    sequencer: [u8; 5],
    controller: [u8; 25],
    graphics: [u8; 9],
    attributes: [u8; 21],
    #[serde(with = "colors")]
    colors: [[u8; 3]; 256],
    color_mask: u8,
    #[serde(with = "ChosenState")]
    chosen: Chosen,
    #[serde(with = "ignored")]
    ignored: Vec<Register>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Chosen")]
struct ChosenState {
    sequencer: u8,
    controller: u8,
    graphics: u8,
    attribute: u8,
    attribute_comes: bool,
    color_written: u8,
    color_read: u8,
    color_part: u8,
    reads_colors: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Register")]
struct RegisterState {
    port: u16,
    index: u8,
}
emu6502_js::list!(ignored, Register, "RegisterState");

#[derive(Serialize, Deserialize)]
#[serde(remote = "Timer")]
struct TimerState {
    #[serde(with = "channels")]
    channels: [Channel; 3],
    #[serde(with = "moment")]
    next: u64,
    remainder: u64,
    speaker: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Channel")]
struct ChannelState {
    from: u32,
    later: Option<u32>,
    started: u64,
    mode: u8,
    halves: u8,
    written: Option<u8>,
    reads_high: bool,
    held: Option<u16>,
    is_waiting: bool,
}
row!(channels, Channel, "ChannelState", 3);

#[derive(Serialize, Deserialize)]
#[serde(remote = "Interrupts")]
struct InterruptsState {
    asked: u8,
    masked: u8,
    busy: u8,
    first: u8,
    reads_busy: bool,
    second_masked: u8,
    #[serde(with = "SetupState")]
    setup: Setup,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Setup")]
enum SetupState {
    Done,
    First(bool),
    Second(bool),
    Last,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Keyboard")]
struct KeyboardState {
    #[serde(with = "keys")]
    held: Vec<Key>,
    sending: VecDeque<u8>,
    code: u8,
    is_full: bool,
    switches_line_20: bool,
    #[serde(with = "moment")]
    next: u64,
    is_live: bool,
}

// Fields that need a little help

/// The card's memory.
mod planes {
    use super::*;

    pub fn serialize<S: Serializer>(planes: &Pages, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(&planes.to_vec())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Pages, D::Error> {
        let bytes: Vec<u8> = serde_bytes::deserialize(from)?;
        exactly(&bytes, PLANE * 4)?;
        let mut planes = Pages::zeros(bytes.len());
        planes.write(0, &bytes);
        Ok(planes)
    }
}

/// Red, green and blue for each of 256 colors.
mod colors {
    use super::*;

    pub fn serialize<S: Serializer>(colors: &[[u8; 3]; 256], to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(colors)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<[[u8; 3]; 256], D::Error> {
        let colors = Vec::<[u8; 3]>::deserialize(from)?;
        let len = colors.len();
        let wrong = |_| D::Error::custom(format!("expected 256 colors, not {len}"));
        colors.try_into().map_err(wrong)
    }
}

/// A tick at which something happens, or `null` for never.
mod moment {
    use super::*;

    pub fn serialize<S: Serializer>(tick: &u64, to: S) -> Result<S::Ok, S::Error> {
        Some(*tick).filter(|tick| *tick != u64::MAX).serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
        Ok(Option::deserialize(from)?.unwrap_or(u64::MAX))
    }
}

/// Keys by name.
mod keys {
    use super::*;

    pub fn serialize<S: Serializer>(keys: &[Key], to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(keys.iter().map(|key| key.name()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Key>, D::Error> {
        let names = Vec::<String>::deserialize(from)?;
        let keys = names.iter().map(|name| super::key(name));
        keys.collect::<Result<_, _>>().map_err(D::Error::custom)
    }
}

/// The key with a name.
pub fn key(name: &str) -> Result<Key, String> {
    Key::named(name).ok_or_else(|| format!("there is no key called \"{name}\""))
}
