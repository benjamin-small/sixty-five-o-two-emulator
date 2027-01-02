//! The NES.

use emu6502_c64::machine::cpu::NextAccess;
use emu6502_c64::machine::{ByteKind, Debugger, Goal, History, Moment};
use emu6502_nes::cartridge::{Board, Cartridge};
use emu6502_nes::machine::Machine;
use emu6502_nes::{Nes, CYCLES_PER_SECOND};
use js_sys::Function;
use serde::Serialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;

use crate::console::{Console, Filmed, Picture};
use crate::debug::{self, RunResult};
use crate::lessons::JsAttempt;
use crate::shared::shared_methods;
use crate::state::{self, to_js, AheadState, CycleState};
use crate::{error, Line};

/// An emulated NES with a cartridge in it.
#[wasm_bindgen(js_name = Nes)]
pub struct JsNes {
    it: Filmed<Nes>,
    debugger: Debugger,
    history: History<Filmed<Nes>>,
}

shared_methods!(JsNes, Nes, Nes, "Changes<NesState>");

#[wasm_bindgen(js_class = Nes)]
impl JsNes {
    /// An NES that has just been switched on, with the cartridge in a `.nes`
    /// file. Throws if it isn't one, or has a board that isn't emulated.
    #[wasm_bindgen(constructor)]
    pub fn new(file: &[u8]) -> Result<Self, JsError> {
        let cartridge = Cartridge::from_file(file).map_err(error)?;
        let mut history = History::default();
        history.every = CYCLES_PER_SECOND;
        Ok(Self {
            it: Filmed::new(Nes::new(cartridge)),
            debugger: Debugger::default(),
            history,
        })
    }

    /// Switch it off and on again. Only what the cartridge's battery keeps is
    /// still there.
    #[wasm_bindgen(js_name = switchOffAndOn)]
    pub fn switch_off_and_on(&mut self) {
        self.forget_past();
        self.it.watch(Nes::switch_off_and_on);
        self.it.whole = Picture::of(&self.it.machine);
        self.it.last = None;
    }

    // Its parts

    /// What it plays, for a script to take. Nothing is collected until
    /// `change({ sound: { enabled: true } })`.
    #[wasm_bindgen(getter, unchecked_return_type = "SoundState")]
    pub fn sound(&self) -> JsValue {
        self.part("sound")
    }

    /// A copy of the console's 2 KB of memory.
    #[wasm_bindgen(getter, unchecked_return_type = "Uint8Array")]
    pub fn ram(&self) -> JsValue {
        self.part("ram")
    }

    /// The video chip.
    #[wasm_bindgen(getter, unchecked_return_type = "PpuState")]
    pub fn ppu(&self) -> JsValue {
        self.part("ppu")
    }

    /// The sound chip.
    #[wasm_bindgen(getter, unchecked_return_type = "ApuState")]
    pub fn apu(&self) -> JsValue {
        self.part("apu")
    }

    /// What each of the four voices that play notes is playing, or why it is silent,
    /// as the chip itself works it out.
    #[wasm_bindgen(getter, unchecked_return_type = "NoteState[]")]
    pub fn notes(&self) -> JsValue {
        let apu = &self.it.machine.apu;
        state::notes((0..apu.voices.len()).map(|voice| apu.note(voice)))
    }

    /// The same for the cartridge's own voices that play notes. An MMC5 has two, and no other board has any.
    #[wasm_bindgen(getter, js_name = cartridgeNotes, unchecked_return_type = "NoteState[]")]
    pub fn cartridge_notes(&self) -> JsValue {
        let chip = match &self.it.machine.cartridge.board {
            Board::Mmc5(chip) => Some(chip),
            _ => None,
        };
        let pulses = chip
            .into_iter()
            .flat_map(|it| (0..it.voices.len()).map(|pulse| it.note(pulse)));
        state::notes(pulses)
    }

    /// Copies sprites and reads recorded sound while the processor is paused.
    #[wasm_bindgen(getter, unchecked_return_type = "CopierState")]
    pub fn copier(&self) -> JsValue {
        self.part("copier")
    }

    /// The first player's controller. To hold a button down:
    ///
    /// `nes.change({ controller1: { buttons: { a: true } } })`
    #[wasm_bindgen(getter, unchecked_return_type = "ControllerState")]
    pub fn controller1(&self) -> JsValue {
        self.part("controller1")
    }

    /// The second player's.
    #[wasm_bindgen(getter, unchecked_return_type = "ControllerState")]
    pub fn controller2(&self) -> JsValue {
        self.part("controller2")
    }

    /// The value last on the processor's bus, seen where nothing answers.
    #[wasm_bindgen(getter, unchecked_return_type = "number")]
    pub fn bus(&self) -> JsValue {
        self.part("bus")
    }

    /// Where the instruction in progress is, and its bank if there are several.
    #[wasm_bindgen(getter, unchecked_return_type = "[number, number | null]")]
    pub fn instruction(&self) -> JsValue {
        self.part("instruction")
    }

    /// What was last stored in each register: the video chip's eight, then `$4000` to `$4017`. For one of
    /// them, `registerAt` is simpler.
    #[wasm_bindgen(getter, unchecked_return_type = "Uint8Array")]
    pub fn last_stores(&self) -> JsValue {
        self.part("last_stores")
    }

    // The cartridge

    /// A copy of the memory for screens that the cartridge has, whatever it is used for. On an MMC5 that is the
    /// 1 KB inside the chip, and most cartridges have none.
    #[wasm_bindgen(getter, js_name = extraScreens)]
    pub fn extra_screens(&self) -> Vec<u8> {
        self.it.machine.cartridge.extra_screens.clone()
    }

    /// The cartridge: its chips and how they are set up. This copies them all.
    /// For less, use `board`, `switches` or the windows.
    #[wasm_bindgen(getter, unchecked_return_type = "CartridgeState")]
    pub fn cartridge(&self) -> JsValue {
        self.part("cartridge")
    }

    /// The switching chip on the cartridge's board, and its registers.
    #[wasm_bindgen(getter, unchecked_return_type = "BoardState")]
    pub fn board(&self) -> JsValue {
        state::board(&self.it.machine.cartridge.board)
    }

    /// The board's name, for showing to people.
    #[wasm_bindgen(getter, js_name = boardName)]
    pub fn board_name(&self) -> String {
        self.it.machine.cartridge.board.name().into()
    }

    /// What the board's register holds that hears a store to an address, of what a program last told it. A
    /// program can't read these, except for three of the MMC5's, which then say something else: see
    /// `registerAt`. `undefined` if nothing there keeps any.
    #[wasm_bindgen(js_name = boardRegister)]
    pub fn board_register(&self, address: u16) -> Option<u8> {
        self.it.machine.cartridge.board.register_at(address)
    }

    /// The number files use for that board.
    #[wasm_bindgen(getter)]
    pub fn mapper(&self) -> u16 {
        self.it.machine.cartridge.board.mapper()
    }

    /// How many bytes each of the cartridge's chips has, or 0 for one it
    /// doesn't have.
    #[wasm_bindgen(getter, js_name = chipSizes, unchecked_return_type = "Record<ChipName, number>")]
    pub fn chip_sizes(&self) -> JsValue {
        #[derive(Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Sizes {
            program_rom: usize,
            program_ram: usize,
            picture_rom: usize,
            picture_ram: usize,
        }
        let cartridge = &self.it.machine.cartridge;
        to_js(&Sizes {
            program_rom: cartridge.prg_rom.len(),
            program_ram: cartridge.prg_ram.len(),
            picture_rom: cartridge.chr_rom.len(),
            picture_ram: cartridge.chr_ram.len(),
        })
    }

    /// What the processor can see of the cartridge now, in address order.
    #[wasm_bindgen(js_name = programWindows, unchecked_return_type = "BankWindow[]")]
    pub fn program_windows(&self) -> JsValue {
        state::windows(self.it.machine.program_windows())
    }

    /// What the video chip can see of the cartridge now, in address order. On the MMC5 this is what
    /// sprites see.
    #[wasm_bindgen(js_name = pictureWindows, unchecked_return_type = "BankWindow[]")]
    pub fn picture_windows(&self) -> JsValue {
        state::windows(self.it.machine.picture_windows())
    }

    /// The same for the background. Only the MMC5 can make that different, while sprites are tall.
    #[wasm_bindgen(js_name = backgroundWindows, unchecked_return_type = "BankWindow[]")]
    pub fn background_windows(&self) -> JsValue {
        state::windows(self.it.machine.background_windows())
    }

    /// Some bytes of one of the cartridge's chips, whether they are in view or not. It stops where the chip
    /// does.
    #[wasm_bindgen(js_name = peekChip)]
    pub fn peek_chip(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ChipName")] chip: &str,
        offset: u32,
        length: u32,
    ) -> Result<Vec<u8>, JsError> {
        let cartridge = &self.it.machine.cartridge;
        let bytes: &[u8] = match chip {
            "ProgramRom" => &cartridge.prg_rom,
            "ProgramRam" => &cartridge.prg_ram,
            "PictureRom" => &cartridge.chr_rom,
            "PictureRam" => &cartridge.chr_ram,
            _ => return Err(error(format!("a cartridge has no chip called \"{chip}\""))),
        };
        let here = bytes.iter().skip(offset as usize).take(length as usize);
        Ok(here.copied().collect())
    }

    /// The latest times a window changed, oldest first.
    #[wasm_bindgen(getter, unchecked_return_type = "Switch[]")]
    pub fn switches(&self) -> JsValue {
        state::switches(&self.it.machine.cartridge)
    }

    /// Set the board up so that a bank of the program is in view, as the
    /// program could have done itself. Returns the first address it shows at,
    /// or `undefined` if there is no such bank.
    #[wasm_bindgen(js_name = showBank)]
    pub fn show_bank(&mut self, bank: u16) -> Option<u16> {
        let window = self.touch().cartridge.show_bank(bank)?;
        Some(window.start)
    }

    /// How the video chip's screens are arranged now.
    #[wasm_bindgen(getter, unchecked_return_type = "MirroringName")]
    pub fn mirroring(&self) -> JsValue {
        state::mirroring(self.it.machine.cartridge.mirroring())
    }

    /// Which screen shows in each of the four places: the two on top, then the
    /// two below them. The console has 0 and 1, and a cartridge can have memory
    /// for 2 and 3. On the MMC5, 2 is the chip's own memory, and 4 is one tile
    /// everywhere.
    #[wasm_bindgen(getter, unchecked_return_type = "number[]")]
    pub fn screens(&self) -> Vec<JsValue> {
        let screens = self.it.machine.cartridge.screens();
        screens.into_iter().map(JsValue::from).collect()
    }

    /// What the cartridge's battery keeps, or `undefined` if it has none.
    /// Store this to keep a game, and give it to `restoreMemory` next time.
    #[wasm_bindgen(js_name = savedMemory)]
    pub fn saved_memory(&self) -> Option<Vec<u8>> {
        self.it.machine.cartridge.saved_memory().map(<[u8]>::to_vec)
    }

    /// Put back what `savedMemory` gave. Returns whether it fits.
    #[wasm_bindgen(js_name = restoreMemory)]
    pub fn restore_memory(&mut self, saved: &[u8]) -> bool {
        self.touch().cartridge.restore_memory(saved)
    }

    // The video chip's memory

    /// Look at several bytes as the video chip sees them: shapes from 0,
    /// screens from `0x2000` and colors from `0x3f00`. Never changes anything.
    ///
    /// On the MMC5, which shapes those are depends on what is being drawn just then. For those of sprites or
    /// of the background, use the windows and `peekChip`.
    #[wasm_bindgen(js_name = peekPictureRange)]
    pub fn peek_picture_range(&self, address: u16, length: u32) -> Vec<u8> {
        let Nes { ppu, cartridge, .. } = &self.it.machine;
        (0..length.min(0x4000))
            .map(|offset| ppu.peek_memory(cartridge, address.wrapping_add(offset as u16)))
            .collect()
    }

    /// Change a byte that the video chip sees. Shapes in ROM stay as they are.
    #[wasm_bindgen(js_name = pokePicture)]
    pub fn poke_picture(&mut self, address: u16, value: u8) {
        let Nes { ppu, cartridge, .. } = self.touch();
        ppu.poke_memory(cartridge, address, value);
    }
}
