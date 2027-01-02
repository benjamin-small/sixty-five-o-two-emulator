//! The parts of the NES.

use std::collections::VecDeque;
use std::sync::Arc;

use emu6502_nes::apu::Apu;
use emu6502_nes::apu::{Fade, Note, Recording, Silence, Slide, Voice};
use emu6502_nes::cartridge::{
    Board, Cartridge, Chip, Mirroring, Mmc1, Mmc2, Mmc3, Mmc5, Namco108, Switch, Window,
};
use emu6502_nes::ppu::{Background, LineSprite, Ppu, SpriteSearch, HEIGHT, WIDTH};
use emu6502_nes::{Buttons, Controller, Copier, Nes};

use super::*;

parts!(Nes, "NES", {
    cpu: CpuState,
    ram: serde_bytes,
    ppu: PpuState,
    apu: ApuState,
    copier: CopierState,
    controller1: ControllerState,
    controller2: ControllerState,
    cartridge: CartridgeState,
    bus: plain,
    instruction: plain,
    last_stores: serde_bytes,
    sound: SoundState,
    activity: ActivityState,
}
    /// The history keeps many copies of the machine, which would each have
    /// their own ROMs after a change to the cartridge.
    fn share_with(&mut self, before: &Self) {
        let (now, before) = (&mut self.cartridge, &before.cartridge);
        for (now, before) in [
            (&mut now.prg_rom, &before.prg_rom),
            (&mut now.chr_rom, &before.chr_rom),
        ] {
            if !Arc::ptr_eq(now, before) && now == before {
                now.clone_from(before);
            }
        }
    }
);

/// The cartridge's board, on its own.
pub fn board(board: &Board) -> JsValue {
    BoardState::serialize(board, &serializer()).expect("plain data converts")
}

/// A list of windows.
pub fn windows(windows: Vec<Window>) -> JsValue {
    to_js(&windows.into_iter().map(OneWindow).collect::<Vec<_>>())
}

/// The switches the cartridge remembers, oldest first.
pub fn switches(cartridge: &Cartridge) -> JsValue {
    let switches = cartridge.switches.iter().copied();
    to_js(&switches.map(OneSwitch).collect::<Vec<_>>())
}

/// What each of some voices plays, or why it is silent.
pub fn notes(notes: impl Iterator<Item = Result<Note, Silence>>) -> JsValue {
    #[derive(Default, Serialize)]
    struct NoteState {
        hertz: Option<f32>,
        volume: u8,
        holds: bool,
        slides_to: Option<f32>,
        silent: Option<String>,
    }
    let notes = notes.map(|note| match note {
        Ok(note) => NoteState {
            hertz: note.hertz,
            volume: note.volume,
            holds: note.holds,
            slides_to: note.slides_to,
            silent: None,
        },
        Err(why) => NoteState {
            silent: Some(format!("{why:?}")),
            ..Default::default()
        },
    });
    to_js(&notes.collect::<Vec<_>>())
}

/// The name of an arrangement of screens.
pub fn mirroring(mirroring: Mirroring) -> JsValue {
    MirroringName::serialize(&mirroring, &serializer()).expect("a name converts")
}

// The video chip

#[derive(Serialize, Deserialize)]
#[serde(remote = "Ppu")]
struct PpuState {
    control: u8,
    mask: u8,
    vblank: bool,
    sprite_zero_hit: bool,
    sprite_overflow: bool,
    sprite_address: u8,
    #[serde(with = "serde_bytes")]
    sprites: [u8; 256],
    #[serde(with = "serde_bytes")]
    line_sprites: [u8; 32],
    #[serde(with = "SearchState")]
    search: SpriteSearch,
    #[serde(with = "loaded")]
    loaded: [LineSprite; 8],
    loaded_count: u8,
    loaded_first: bool,
    address: u16,
    next_address: u16,
    fine_x: u8,
    second_write: bool,
    read_buffer: u8,
    last_data_read: u64,
    #[serde(with = "BackgroundState")]
    background: Background,
    #[serde(with = "block")]
    screens: Box<[u8; 0x800]>,
    #[serde(with = "serde_bytes")]
    palette: [u8; 32],
    line: u16,
    dot: u16,
    dots: u64,
    odd_frame: bool,
    ready: bool,
    was_showing: u8,
    missed_vblank: bool,
    bus: u8,
    bus_fades: [u64; 8],
    #[serde(with = "block")]
    picture: Box<[u8; WIDTH * HEIGHT]>,
    #[serde(with = "serde_bytes")]
    tints: [u8; HEIGHT],
    frame: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SpriteSearch")]
struct SearchState {
    latch: u8,
    copied: u8,
    left: u8,
    done: bool,
    has_first: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "LineSprite")]
struct LineSpriteState {
    x: u8,
    attributes: u8,
    low: u8,
    high: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Background")]
struct BackgroundState {
    tile: u8,
    colors: u8,
    low: u8,
    high: u8,
    low_pixels: u16,
    high_pixels: u16,
    low_colors: u16,
    high_colors: u16,
}

// The sound chip

#[derive(Serialize, Deserialize)]
#[serde(remote = "Apu")]
struct ApuState {
    #[serde(with = "voices")]
    voices: [Voice; 4],
    #[serde(with = "slides")]
    slides: [Slide; 2],
    triangle_left: u8,
    triangle_restarts: bool,
    noise: u16,
    #[serde(with = "RecordingState")]
    recording: Recording,
    frame_control: u8,
    frame_cycle: u32,
    restart_in: u8,
    interrupting: bool,
    can_read: bool,
    #[serde(with = "register_writes")]
    writes: VecDeque<RegisterWrite>,
    most_writes: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Voice")]
struct VoiceState {
    registers: [u8; 4],
    enabled: bool,
    length: u8,
    holds: bool,
    next_holds: Option<bool>,
    next_length: Option<u8>,
    timer: u16,
    step: u8,
    #[serde(with = "FadeState")]
    fade: Fade,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Fade")]
struct FadeState {
    volume: u8,
    timer: u8,
    restarts: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Slide")]
struct SlideState {
    timer: u8,
    restarts: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Recording")]
struct RecordingState {
    registers: [u8; 4],
    address: u16,
    left: u16,
    buffer: Option<u8>,
    bits: u8,
    bits_left: u8,
    silent: bool,
    timer: u16,
    level: u8,
    interrupting: bool,
    start_in: u8,
}

// Everything around the chips

#[derive(Serialize, Deserialize)]
#[serde(remote = "Copier")]
struct CopierState {
    page: Option<u8>,
    done: u16,
    byte: Option<u8>,
    has_paused: bool,
    sound_waited: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Controller")]
struct ControllerState {
    #[serde(with = "ButtonsState")]
    buttons: Buttons,
    waiting: u8,
    looking: bool,
    last_read: Option<u64>,
    sent: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Buttons")]
struct ButtonsState {
    a: bool,
    b: bool,
    select: bool,
    start: bool,
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

// The cartridge

#[derive(Serialize, Deserialize)]
#[serde(remote = "Cartridge")]
struct CartridgeState {
    #[serde(with = "rom")]
    prg_rom: Arc<Vec<u8>>,
    #[serde(with = "serde_bytes")]
    prg_ram: Vec<u8>,
    #[serde(with = "rom")]
    chr_rom: Arc<Vec<u8>>,
    #[serde(with = "serde_bytes")]
    chr_ram: Vec<u8>,
    battery: bool,
    #[serde(with = "MirroringName")]
    wiring: Mirroring,
    #[serde(with = "serde_bytes")]
    extra_screens: Vec<u8>,
    #[serde(with = "BoardState")]
    board: Board,
    #[serde(with = "switch_list")]
    switches: VecDeque<Switch>,
    most_switches: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Board", tag = "kind")]
enum BoardState {
    Nrom,
    Mmc1(#[serde(with = "Mmc1State")] Mmc1),
    Uxrom {
        bank: u8,
    },
    Cnrom {
        bank: u8,
    },
    Mmc3(#[serde(with = "Mmc3State")] Mmc3),
    Axrom {
        bank: u8,
        second_screen: bool,
    },
    Gxrom {
        program_bank: u8,
        picture_bank: u8,
    },
    ColorDreams {
        program_bank: u8,
        picture_bank: u8,
    },
    Bnrom {
        bank: u8,
    },
    Nina001 {
        program_bank: u8,
        picture_banks: [u8; 2],
    },
    Camerica {
        bank: u8,
        second_screen: Option<bool>,
    },
    Dxrom(#[serde(with = "Namco108State")] Namco108),
    Mmc2(#[serde(with = "Mmc2State")] Mmc2),
    Mmc4(#[serde(with = "Mmc2State")] Mmc2),
    Txsrom(#[serde(with = "Mmc3State")] Mmc3),
    Tqrom(#[serde(with = "Mmc3State")] Mmc3),
    Mmc5(#[serde(with = "boxed_mmc5")] Box<Mmc5>),
}

/// Its fields are described in `emu6502_nes::cartridge::Mmc5`.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Mmc5")]
struct Mmc5State {
    program_mode: u8,
    picture_mode: u8,
    protect: [u8; 2],
    extra_mode: u8,
    screens: u8,
    fill_tile: u8,
    fill_colors: u8,
    program_banks: [u8; 5],
    picture_banks: [u16; 12],
    picture_numbers: [u8; 12],
    background_last: bool,
    high_bits: u8,
    target: u8,
    enabled: bool,
    interrupting: bool,
    factors: [u8; 2],
    split: u8,
    split_scroll: u8,
    split_bank: u8,
    #[serde(with = "two_voices")]
    voices: [Voice; 2],
    beat_cycle: u16,
    level: u8,
    listens: bool,
    end_interrupts: bool,
    ended: bool,
    tall: bool,
    showing: bool,
    drawing: bool,
    line: u8,
    reads: u16,
    last_address: u16,
    same: u8,
    quiet_for: u8,
    tile: u16,
    split_line: u8,
    split_tile: Option<(u8, u8)>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Mmc2")]
struct Mmc2State {
    program_bank: u8,
    picture_banks: [[u8; 2]; 2],
    second: [bool; 2],
    #[serde(with = "chosen_mirroring")]
    mirroring: Option<Mirroring>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Namco108")]
struct Namco108State {
    select: u8,
    banks: [u8; 8],
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Mmc1")]
struct Mmc1State {
    received: u8,
    count: u8,
    control: u8,
    picture_low: u8,
    picture_high: u8,
    program: u8,
    last_write: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Mmc3")]
struct Mmc3State {
    select: u8,
    banks: [u8; 8],
    #[serde(with = "chosen_mirroring")]
    mirroring: Option<Mirroring>,
    ram_enabled: bool,
    ram_protected: bool,
    latch: u8,
    counter: u8,
    reload: bool,
    enabled: bool,
    interrupting: bool,
    wire: bool,
    low_since: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Mirroring")]
enum MirroringName {
    Horizontal,
    Vertical,
    FirstOnly,
    SecondOnly,
    FourScreens,
    Chosen,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Chip")]
enum ChipName {
    ProgramRom,
    ProgramRam,
    PictureRom,
    PictureRam,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Window")]
struct WindowState {
    start: u16,
    size: usize,
    #[serde(with = "ChipName")]
    chip: Chip,
    bank: usize,
    offset: usize,
    fixed: bool,
}

#[derive(Serialize)]
struct OneWindow(#[serde(with = "WindowState")] Window);

#[derive(Serialize, Deserialize)]
#[serde(remote = "Switch")]
struct SwitchState {
    cycle: u64,
    instruction: u16,
    instruction_bank: Option<u16>,
    address: u16,
    value: u8,
    from: usize,
    #[serde(with = "ChipName")]
    from_chip: Chip,
    #[serde(with = "WindowState")]
    window: Window,
}

#[derive(Serialize, Deserialize)]
struct OneSwitch(#[serde(with = "SwitchState")] Switch);

// Fields that need a little help

/// A block of bytes with a set size.
mod block {
    use super::*;

    pub fn serialize<S: Serializer, const N: usize>(
        bytes: &[u8; N],
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: Deserializer<'de>, const N: usize>(
        from: D,
    ) -> Result<Box<[u8; N]>, D::Error> {
        let bytes: Vec<u8> = serde_bytes::deserialize(from)?;
        exactly(&bytes, N)?;
        Ok(bytes.into_boxed_slice().try_into().expect("just checked"))
    }
}

mod boxed_mmc5 {
    use super::*;

    pub fn serialize<S: Serializer>(chip: &Mmc5, to: S) -> Result<S::Ok, S::Error> {
        Mmc5State::serialize(chip, to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Box<Mmc5>, D::Error> {
        Mmc5State::deserialize(from).map(Box::new)
    }
}

/// A ROM, which copies of the machine share.
mod rom {
    use super::*;

    pub fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Arc<Vec<u8>>, D::Error> {
        let bytes: Vec<u8> = serde_bytes::deserialize(from)?;
        Ok(Arc::new(bytes))
    }
}

mod switch_list {
    use super::*;

    pub fn serialize<S: Serializer>(list: &VecDeque<Switch>, to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(list.iter().copied().map(OneSwitch))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<VecDeque<Switch>, D::Error> {
        let list = Vec::<OneSwitch>::deserialize(from)?;
        Ok(list.into_iter().map(|OneSwitch(switch)| switch).collect())
    }
}

row!(loaded, LineSprite, "LineSpriteState", 8);
row!(voices, Voice, "VoiceState", 4);
row!(two_voices, Voice, "VoiceState", 2);
row!(slides, Slide, "SlideState", 2);
optional!(chosen_mirroring, Mirroring, "MirroringName");
