//! What the two computers have in common, and keeping their pictures.

use emu6502_c64::machine::cpu::{BusCycle, Cpu};
use emu6502_c64::machine::{
    Activity, Levels, LoadError, Machine, Region, Screen, Sound, SoundVoice,
};
use emu6502_c64::C64;
use emu6502_nes::Nes;
use wasm_bindgen::Clamped;

use crate::state::Parts;

/// A computer with a picture.
pub trait Console: Machine + Parts {
    /// How many clock cycles the real one runs in a second.
    const CYCLES_PER_SECOND: u64;

    /// Its picture as it is now.
    fn view(&self) -> Screen<'_> {
        self.screen().expect("it has a picture")
    }

    /// Where the next pixels go, or `None` while that is outside the picture.
    fn beam(&self) -> Option<(usize, usize)>;

    /// The names of missing hardware the program has tried to use.
    fn missing(&self) -> Vec<String>;
}

impl Console for C64 {
    const CYCLES_PER_SECOND: u64 = emu6502_c64::CYCLES_PER_SECOND;

    fn beam(&self) -> Option<(usize, usize)> {
        self.vic.beam()
    }

    fn missing(&self) -> Vec<String> {
        self.unsupported.names().map(String::from).collect()
    }
}

impl Console for Nes {
    const CYCLES_PER_SECOND: u64 = emu6502_nes::CYCLES_PER_SECOND;

    fn beam(&self) -> Option<(usize, usize)> {
        self.ppu.beam()
    }

    /// Nothing is.
    fn missing(&self) -> Vec<String> {
        Vec::new()
    }
}

/// A picture, apart from the machine that drew it.
#[derive(Clone, Default)]
pub struct Picture {
    /// One color number for each pixel.
    pub pixels: Vec<u8>,
    /// Which set of colors each row uses, if there are several.
    pub tints: Vec<u8>,
}

impl Picture {
    /// The machine's picture as it is now.
    pub fn of(machine: &impl Console) -> Self {
        let screen = machine.view();
        Self {
            pixels: screen.pixels.to_vec(),
            tints: screen.tints.to_vec(),
        }
    }

    /// Red, green, blue and opacity for each pixel, which is what a canvas
    /// takes.
    pub fn in_color(&self, machine: &impl Console) -> Clamped<Vec<u8>> {
        let screen = Screen {
            pixels: &self.pixels,
            tints: &self.tints,
            ..machine.view()
        };
        let mut bytes = Vec::with_capacity(self.pixels.len() * 4);
        for [red, green, blue] in screen.colors() {
            bytes.extend([red, green, blue, 0xFF]);
        }
        Clamped(bytes)
    }
}

/// A machine that keeps the last picture it finished. The debugger runs this
/// one, so that no picture is missed however it is run.
pub struct Filmed<M> {
    pub machine: M,
    /// The last frame that was finished.
    pub whole: Picture,
    /// What happened in the last cycle.
    pub last: Option<BusCycle>,
}

/// Leaves out the finished picture. The history keeps many of these, and can
/// find that again by running one.
impl<M: Clone> Clone for Filmed<M> {
    fn clone(&self) -> Self {
        Self {
            machine: self.machine.clone(),
            whole: Picture::default(),
            last: self.last,
        }
    }
}

impl<M: Console> Filmed<M> {
    pub fn new(machine: M) -> Self {
        Self {
            whole: Picture::of(&machine),
            machine,
            last: None,
        }
    }

    /// How many frames it has finished.
    pub fn frame(&self) -> u64 {
        self.machine.view().frame
    }

    /// The width and height of its picture in pixels.
    pub fn screen_size(&self) -> (usize, usize) {
        let screen = self.machine.view();
        (screen.width, screen.height)
    }

    /// Do something that may finish frames, and keep the last one.
    pub fn watch<T>(&mut self, act: impl FnOnce(&mut M) -> T) -> T {
        let frame = self.frame();
        let result = act(&mut self.machine);
        let screen = self.machine.view();
        if screen.frame != frame {
            // This goes on all the time, so use the same memory again.
            self.whole.pixels.clear();
            self.whole.pixels.extend_from_slice(screen.pixels);
            self.whole.tints.clear();
            self.whole.tints.extend_from_slice(screen.tints);
        }
        result
    }
}

impl<M: Console> Machine for Filmed<M> {
    fn tick(&mut self) -> BusCycle {
        let done = self.watch(M::tick);
        self.last = Some(done);
        done
    }

    // The rest is the machine's own.

    fn cpu(&self) -> &Cpu {
        self.machine.cpu()
    }
    fn cpu_mut(&mut self) -> &mut Cpu {
        self.machine.cpu_mut()
    }
    fn reset(&mut self) {
        self.machine.reset();
    }
    fn peek(&self, address: u16) -> u8 {
        self.machine.peek(address)
    }
    fn poke(&mut self, address: u16, value: u8) {
        self.machine.poke(address, value);
    }
    fn bus_read(&mut self, address: u16) -> u8 {
        self.machine.bus_read(address)
    }
    fn bus_write(&mut self, address: u16, value: u8) {
        self.machine.bus_write(address, value);
    }
    fn code_hints(&self) -> Vec<u16> {
        self.machine.code_hints()
    }
    fn can_change_by_itself(&self, address: u16) -> bool {
        self.machine.can_change_by_itself(address)
    }
    fn shows_writes(&self, address: u16) -> bool {
        self.machine.shows_writes(address)
    }
    fn read_changes(&self, read: u16, shown: u16) -> bool {
        self.machine.read_changes(read, shown)
    }
    fn bank_at(&self, address: u16) -> Option<u16> {
        self.machine.bank_at(address)
    }
    fn regions(&self) -> &[Region] {
        self.machine.regions()
    }
    fn activity(&self) -> &Activity {
        self.machine.activity()
    }
    fn activity_mut(&mut self) -> &mut Activity {
        self.machine.activity_mut()
    }
    fn screen(&self) -> Option<Screen<'_>> {
        self.machine.screen()
    }
    fn sound(&self) -> Option<&Sound> {
        self.machine.sound()
    }
    fn sound_mut(&mut self) -> Option<&mut Sound> {
        self.machine.sound_mut()
    }
    fn voices(&self) -> &[SoundVoice] {
        self.machine.voices()
    }
    fn levels_ahead(&self, apart: u32, count: usize) -> Vec<Levels> {
        self.machine.levels_ahead(apart, count)
    }
    fn load(&mut self, address: u16, program: &[u8]) -> Result<(), LoadError> {
        self.machine.load(address, program)
    }
}
