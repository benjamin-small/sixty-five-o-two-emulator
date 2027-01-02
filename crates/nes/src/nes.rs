//! The whole machine.

use alloc::vec;
use alloc::vec::Vec;

use emu6502_machine::cpu::{Bus, BusCycle, Cpu, OtherAccess};
use emu6502_machine::{
    Activity, Filter, Levels, Machine, Region, Register, RegisterWrite, Screen, Sound, SoundVoice,
};

use crate::apu::{self, Apu};
use crate::cartridge::{Board, Cartridge, Mmc5, Switch, Window};
use crate::controller::Controller;
use crate::palette::PALETTE;
use crate::ppu::{Ppu, HEIGHT, WIDTH};

/// How many clock cycles an American NES runs each second.
pub const CYCLES_PER_SECOND: u64 = 1_789_773;

/// How many dots the video chip has drawn in a cycle by the time the processor
/// reads or writes. It draws the rest of the three after that.
const DOTS_BEFORE: usize = 2;

/// Copies memory while the processor is paused.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Copier {
    /// The page of memory it is copying to the video chip's sprites.
    pub page: Option<u8>,
    /// How many bytes of it are done.
    pub done: u16,
    /// The byte it has read and not yet written.
    pub byte: Option<u8>,
    /// Whether it has the processor paused.
    pub has_paused: bool,
    /// How many cycles the sound chip has waited for a byte, which has to be at
    /// least two.
    pub sound_waited: u8,
}

/// An American NES with a cartridge in it.
///
/// Every part is a public field. Read or change any of them between ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nes {
    /// The processor. Its `irq`, `nmi` and `rdy` lines are set by the other
    /// parts on every cycle.
    pub cpu: Cpu,
    /// The console's own memory: 2 KB, which shows four times.
    pub ram: [u8; 0x800],
    /// The video chip, at `$2000`.
    pub ppu: Ppu,
    /// The sound chip, at `$4000`.
    pub apu: Apu,
    /// Copies sprites, and reads recorded sound.
    pub copier: Copier,
    /// The first player's controller, at `$4016`.
    pub controller1: Controller,
    /// The second player's, at `$4017`.
    pub controller2: Controller,
    /// The cartridge.
    pub cartridge: Cartridge,
    /// The value last on the processor's bus, seen where nothing answers.
    pub bus: u8,
    /// Where the instruction in progress is, and its bank if there are several.
    pub instruction: (u16, Option<u16>),
    /// What was last stored in each register: the video chip's eight from `$2000`, then `$4000` to
    /// `$4017`. The chips themselves forget some of these, so this is for showing. See
    /// [`register_at`](Machine::register_at).
    pub last_stores: [u8; 32],
    /// What the sound chip plays, for an app to take.
    pub sound: Sound,
    /// What the processor has been touching.
    pub activity: Activity,
}

impl Nes {
    /// An NES that has just been switched on. Its first cycles reset the
    /// processor, which then starts the program in the cartridge.
    pub fn new(cartridge: Cartridge) -> Self {
        Self {
            cpu: Cpu {
                has_decimal: false,
                ..Cpu::new()
            },
            ram: [0; 0x800],
            ppu: Ppu::default(),
            apu: Apu::default(),
            copier: Copier::default(),
            controller1: Controller::default(),
            controller2: Controller::default(),
            cartridge,
            bus: 0,
            instruction: (0, None),
            last_stores: [0; 32],
            sound: Sound {
                filters: vec![Filter::below(90), Filter::above(14_000)],
                ..Sound::new(CYCLES_PER_SECOND as u32)
            },
            activity: Activity::default(),
        }
    }

    /// Switch it off and on again. Only what the cartridge's battery keeps is
    /// still there, and what is held on the controllers. Whoever is listening goes
    /// on listening.
    pub fn switch_off_and_on(&mut self) {
        let mut cartridge = self.cartridge.clone();
        cartridge.switch_off();
        let buttons = [self.controller1.buttons, self.controller2.buttons];
        let (enabled, recent_limit) = (self.activity.enabled, self.activity.recent_limit);
        let sound = self.sound.clone();
        *self = Self::new(cartridge);
        self.sound = sound;
        [self.controller1.buttons, self.controller2.buttons] = buttons;
        self.activity.enabled = enabled;
        self.activity.recent_limit = recent_limit;
    }

    /// What the processor can see of the cartridge now, in address order.
    pub fn program_windows(&self) -> Vec<Window> {
        self.cartridge.program_windows()
    }

    /// What the video chip can see of the cartridge now, in address order. On the
    /// MMC5 this is what sprites see.
    pub fn picture_windows(&self) -> Vec<Window> {
        self.cartridge.picture_windows()
    }

    /// The same for the background, which only the MMC5 can make different. It doesn't if a program
    /// switched the picture on where the chip couldn't hear it.
    pub fn background_windows(&self) -> Vec<Window> {
        match &self.cartridge.board {
            Board::Mmc5(chip) if self.ppu.is_showing() && !chip.showing => self.picture_windows(),
            _ => self.cartridge.background_windows(),
        }
    }

    /// How high each voice's wave is right now, in the order of [`Machine::voices`]. Those in the
    /// cartridge come after the sound chip's.
    pub fn levels(&self) -> Levels {
        let chip = match &self.cartridge.board {
            Board::Mmc5(chip) => Some(&**chip),
            _ => None,
        };
        with_cartridge(self.apu.levels(), chip)
    }

    fn read_at(&mut self, address: u16, cycle: u64) -> u8 {
        let value = match address {
            0x2000..=0x3FFF => self.ppu.read(&mut self.cartridge, address),
            // The sound chip shares a chip with the processor, and answers it
            // without using the wires outside.
            0x4015 => return self.apu.read_status() | self.bus & 0x20,
            0x4016 => self.bus & 0xE0 | self.controller1.read(cycle),
            0x4017 => self.bus & 0xE0 | self.controller2.read(cycle),
            0x5000..=0xFFFF => self.cartridge.read(address, self.bus),
            _ => self.peek(address),
        };
        self.bus = value;
        value
    }

    /// `by` is the instruction that does it, and its bank. An app has none.
    fn write_at(&mut self, address: u16, value: u8, cycle: u64, by: Option<(u16, Option<u16>)>) {
        self.bus = value;
        if let Some(index) = register_index(address) {
            self.last_stores[index] = value;
        }
        let sound_write = RegisterWrite {
            cycle,
            instruction: by.map(|(instruction, _)| instruction),
            instruction_bank: by.and_then(|(_, bank)| bank),
            address,
            value,
        };
        match address {
            0x0000..=0x1FFF => self.ram[address as usize & 0x7FF] = value,
            0x2000..=0x3FFF => {
                self.cartridge.hear_store(address, value);
                self.ppu.write(&mut self.cartridge, address, value);
            }
            0x4014 => self.copier.page = Some(value),
            0x4016 => {
                self.controller1.set_looking(value & 1 != 0);
                self.controller2.set_looking(value & 1 != 0);
            }
            0x4000..=0x4017 => {
                self.apu.remember(sound_write);
                self.apu.write(address, value);
            }
            0x4018..=0x4FFF => {}
            0x5000..=0xFFFF => {
                let has_voices = matches!(self.cartridge.board, Board::Mmc5(_));
                if has_voices && address <= 0x5015 {
                    self.apu.remember(sound_write);
                }
                let (instruction, instruction_bank) = self.instruction;
                for (was, window) in self.cartridge.write(address, value, cycle) {
                    self.cartridge.remember(Switch {
                        cycle,
                        instruction,
                        instruction_bank,
                        address,
                        value,
                        from: was.bank,
                        from_chip: was.chip,
                        window,
                    });
                }
            }
        }
    }

    /// Run the processor for a cycle.
    fn tick_cpu(&mut self) -> BusCycle {
        let sound_waits = self.apu.recording.wants_byte();
        if !sound_waits {
            self.copier.sound_waited = 0;
        }
        let copies = self.copier.page.is_some();
        self.cpu.rdy = !(sound_waits || copies);
        let is_reading = self.cpu.next_access().write.is_none();

        let mut other = None;
        if !self.cpu.rdy && is_reading {
            if self.copier.has_paused {
                other = self.copy(sound_waits);
            }
            self.copier.has_paused = true;
            self.copier.sound_waited = self.copier.sound_waited.saturating_add(sound_waits as u8);
        }
        // It has its byte. By the next cycle it may already want another.
        if !self.apu.recording.wants_byte() {
            self.copier.sound_waited = 0;
        }
        // To the processor, the rest of the machine is its bus. Take it out
        // for a moment so that both can be changed.
        let mut cpu = core::mem::take(&mut self.cpu);
        let cycle = cpu.cycles;
        let mut done = if other.is_some() {
            cpu.tick(&mut CutOff(self))
        } else {
            cpu.tick(&mut Wires { nes: self, cycle })
        };
        self.cpu = cpu;
        done.other = other;
        if self.cpu.rdy {
            self.copier.has_paused = false;
        }
        done
    }

    /// Read or write a byte while the processor is paused, if it is time to.
    fn copy(&mut self, sound_waits: bool) -> Option<OtherAccess> {
        let cycle = self.cpu.cycles;
        if self.apu.can_read {
            if sound_waits && self.copier.sound_waited >= 2 {
                let address = self.apu.recording.address;
                let value = self.read_at(address, cycle);
                self.apu.recording.take(value);
                return Some(OtherAccess {
                    address,
                    value,
                    is_write: false,
                });
            }
            let address = (self.copier.page? as u16) << 8 | self.copier.done;
            let value = self.read_at(address, cycle);
            self.copier.byte = Some(value);
            return Some(OtherAccess {
                address,
                value,
                is_write: false,
            });
        }
        let value = self.copier.byte.take()?;
        self.write_at(0x2004, value, cycle, None);
        self.copier.done = self.copier.done.saturating_add(1);
        if self.copier.done >= 256 {
            (self.copier.page, self.copier.done) = (None, 0);
        }
        Some(OtherAccess {
            address: 0x2004,
            value,
            is_write: true,
        })
    }
}

/// How the processor reaches everything else.
struct Wires<'a> {
    nes: &'a mut Nes,
    cycle: u64,
}

impl Bus for Wires<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.nes.read_at(address, self.cycle)
    }

    fn write(&mut self, address: u16, value: u8) {
        let by = Some(self.nes.instruction);
        self.nes.write_at(address, value, self.cycle, by);
    }
}

/// The same while something else is using the wires. The processor is paused, so
/// it only reads, and nothing hears it.
struct CutOff<'a>(&'a mut Nes);

impl Bus for CutOff<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.peek(address)
    }

    fn write(&mut self, _: u16, _: u8) {}
}

impl Machine for Nes {
    fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    /// The sound chip goes first, then the video chip's dots with the processor
    /// between two of them. That order never changes, so the same start always
    /// gives the same result.
    fn tick(&mut self) -> BusCycle {
        self.apu.tick();
        self.cartridge.tick();
        self.sound.hear(self.levels(), apu::mix);
        for _ in 0..DOTS_BEFORE {
            self.ppu.tick(&mut self.cartridge);
        }
        let done = self.tick_cpu();
        if done.is_opcode_fetch {
            self.instruction = (done.address, self.cartridge.bank_at(done.address));
        }
        for _ in DOTS_BEFORE..3 {
            self.ppu.tick(&mut self.cartridge);
        }
        self.cpu.nmi = self.ppu.interrupting();
        self.cpu.irq = self.apu.interrupting
            || self.apu.recording.interrupting
            || self.cartridge.interrupting();
        self.cpu.look_at_interrupts();
        self.activity.record(done);
        done
    }

    /// Press the reset button. Memory, the picture and the cartridge stay as
    /// they are, except that an MMC5 puts some of its registers back.
    fn reset(&mut self) {
        self.cpu.reset();
        self.ppu.reset();
        self.apu.reset();
        self.copier = Copier::default();
        self.cartridge.reset();
        // The chips have dropped these.
        for address in [0x2005, 0x2006, 0x4014, 0x4015] {
            if let Some(index) = register_index(address) {
                self.last_stores[index] = 0;
            }
        }
    }

    fn peek(&self, address: u16) -> u8 {
        match address {
            0x0000..=0x1FFF => self.ram[address as usize & 0x7FF],
            0x2000..=0x3FFF => self.ppu.peek(&self.cartridge, address),
            0x4015 => self.apu.peek_status() | self.bus & 0x20,
            0x4016 => self.bus & 0xE0 | self.controller1.peek(),
            0x4017 => self.bus & 0xE0 | self.controller2.peek(),
            0x4000..=0x4FFF => self.bus,
            0x5000..=0xFFFF => self.cartridge.peek(address).unwrap_or(self.bus),
        }
    }

    /// Change a byte directly. In the cartridge this changes the program itself,
    /// in the bank showing there now. For the video chip it does what a write
    /// would, except to `$2002`.
    ///
    /// For the sound chip it changes the number the chip keeps. A new pitch, volume
    /// or shape is heard at once. It can't start or stop a note: a poke to `$4011`
    /// or `$4017` isn't heard, and one to `$4015`, or an MMC5's `$5015`, does nothing. To do more, change
    /// the chips' fields, or use [`bus_write`](Machine::bus_write).
    fn poke(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x1FFF => self.ram[address as usize & 0x7FF] = value,
            0x2000..=0x3FFF => match address & 7 {
                register @ 0..=1 => {
                    match register {
                        0 => self.ppu.control = value,
                        _ => self.ppu.mask = value,
                    }
                    self.cartridge.hear_store(address, value);
                }
                2 => {
                    self.ppu.vblank = value & 0x80 != 0;
                    self.ppu.sprite_zero_hit = value & 0x40 != 0;
                    self.ppu.sprite_overflow = value & 0x20 != 0;
                }
                3 => {
                    self.ppu.sprite_address = value;
                    self.last_stores[3] = value;
                }
                4 => self.ppu.sprites[self.ppu.sprite_address as usize] = value,
                7 => {
                    let at = self.ppu.address;
                    self.ppu.poke_memory(&mut self.cartridge, at, value);
                }
                _ => {}
            },
            0x4000..=0x400F => {
                let from_start = address as usize - 0x4000;
                self.apu.voices[from_start / 4].registers[from_start % 4] = value;
                self.last_stores[from_start + 8] = value;
            }
            0x4010..=0x4013 => self.apu.recording.registers[address as usize - 0x4010] = value,
            0x4017 => self.apu.frame_control = value,
            0x4014..=0x4FFF => {}
            0x5000..=0xFFFF => {
                self.cartridge.poke(address, value);
            }
        }
    }

    fn bus_read(&mut self, address: u16) -> u8 {
        self.read_at(address, self.cpu.cycles)
    }

    fn bus_write(&mut self, address: u16, value: u8) {
        self.write_at(address, value, self.cpu.cycles, None);
    }

    fn bank_at(&self, address: u16) -> Option<u16> {
        self.cartridge.bank_at(address)
    }

    /// The chips can, and so can anything in the cartridge that may be switched.
    /// Memory shows in four places, so a write to one changes the others.
    fn can_change_by_itself(&self, address: u16) -> bool {
        address >= 0x0800
    }

    /// The video and sound chips show something else than what was written, and so
    /// does an MMC5. Its memory shows it.
    fn shows_writes(&self, address: u16) -> bool {
        !(0x2000..0x5C00).contains(&address)
    }

    /// Reading what is finished or asking to interrupt clears it, and the
    /// controllers and the video chip's memory go on to the next. An MMC5 notices
    /// when the processor reads where to go at the end of a picture.
    fn read_changes(&self, read: u16, shown: u16) -> bool {
        let register = |address: u16| match address {
            0x2000..=0x3FFF => 0x2000 | address & 7,
            _ => address,
        };
        if let Board::Mmc5(chip) = &self.cartridge.board {
            match shown {
                0x5010 => return read == 0x5010 || chip.listens && read & 0xC000 == 0x8000,
                0x5204 => return matches!(read, 0x5204 | 0xFFFA | 0xFFFB),
                _ => {}
            }
        }
        matches!(register(read), 0x2002 | 0x2007 | 0x4015..=0x4017)
            && register(read) == register(shown)
    }

    fn regions(&self) -> &[Region] {
        crate::regions::regions(&self.cartridge)
    }

    fn activity(&self) -> &Activity {
        &self.activity
    }

    fn activity_mut(&mut self) -> &mut Activity {
        &mut self.activity
    }

    fn sound(&self) -> Option<&Sound> {
        Some(&self.sound)
    }

    fn sound_mut(&mut self) -> Option<&mut Sound> {
        Some(&mut self.sound)
    }

    /// The sound chip's, and then those in the cartridge if it has any.
    fn voices(&self) -> &[SoundVoice] {
        match &self.cartridge.board {
            Board::Mmc5(_) => &apu::VOICES_WITH_MMC5,
            _ => &apu::VOICES,
        }
    }

    fn levels_ahead(&self, apart: u32, count: usize) -> Vec<Levels> {
        let mut apu = self.apu.clone();
        let mut chip = match &self.cartridge.board {
            Board::Mmc5(chip) => Some(chip.clone()),
            _ => None,
        };
        let mut ahead = Vec::new();
        for _ in 0..count {
            ahead.push(with_cartridge(apu.levels(), chip.as_deref()));
            for _ in 0..apart {
                apu.tick();
                if let Some(chip) = &mut chip {
                    chip.tick_sound();
                }
                if apu.recording.wants_byte() {
                    let byte = self.peek(apu.recording.address);
                    apu.recording.take(byte);
                }
            }
        }
        ahead
    }

    /// The register of the video chip, or of the sound chip and what shares its addresses. Of the
    /// cartridges' chips, only the MMC5 has any that can be read, so only its are here. For the
    /// others see [`Board::register_at`].
    ///
    /// ```
    /// use emu6502_nes::cartridge::{Board, Cartridge, Mirroring};
    /// use emu6502_nes::{machine::Machine, Nes};
    ///
    /// let board = Board::Nrom;
    /// let cartridge = Cartridge::new(board, vec![0; 0x8000], vec![], Mirroring::Vertical);
    /// let mut nes = Nes::new(cartridge);
    /// // Copy page 2 to the sprites. A program can't read that back, but you can.
    /// nes.bus_write(0x4014, 0x02);
    /// let copy = nes.register_at(0x4014).unwrap();
    /// assert_eq!((copy.reads, copy.stored), (None, Some(0x02)));
    /// ```
    fn register_at(&self, address: u16) -> Option<Register> {
        if let (Board::Mmc5(_), 0x5000..=0x5BFF) = (&self.cartridge.board, address) {
            let answers = match address {
                0x5010 => 0x81,
                0x5015 => 0x03,
                0x5204 => 0xC0,
                0x5205 | 0x5206 => 0xFF,
                _ => 0,
            };
            return Some(Register {
                reads: (answers != 0).then(|| self.peek(address)),
                answers,
                stored: Some(self.cartridge.board.register_at(address)?),
            });
        }
        let last = self.last_stores[register_index(address)?];
        let (answers, stored) = match address {
            0x2000..=0x3FFF => match address & 7 {
                0 => (0, Some(self.ppu.control)),
                1 => (0, Some(self.ppu.mask)),
                2 => (0xE0, None),
                7 if self.ppu.is_at_colors() => (0x3F, None),
                4 | 7 => (0xFF, None),
                _ => (0, Some(last)),
            },
            // The triangle and the noise do nothing with one of theirs.
            0x4009 | 0x400D => return None,
            // A slide changes the pitch that a pulse keeps, and that isn't a store.
            0x4002 | 0x4003 | 0x4006 | 0x4007 => (0, Some(last)),
            0x4000..=0x400F => {
                let from_start = usize::from(address - 0x4000);
                let voice = &self.apu.voices[from_start / 4];
                (0, Some(voice.registers[from_start % 4]))
            }
            0x4010..=0x4013 => {
                let recording = &self.apu.recording;
                (0, Some(recording.registers[usize::from(address - 0x4010)]))
            }
            0x4014 => (0, Some(last)),
            0x4015 => (0xDF, Some(last)),
            0x4017 => (0x1F, Some(self.apu.frame_control)),
            _ => (0x1F, Some(last)),
        };
        Some(Register {
            reads: (answers != 0).then(|| self.peek(address)),
            answers,
            stored,
        })
    }

    fn screen(&self) -> Option<Screen<'_>> {
        Some(Screen {
            width: WIDTH,
            height: HEIGHT,
            pixels: &self.ppu.picture[..],
            palette: &PALETTE,
            tints: &self.ppu.tints,
            frame: self.ppu.frame,
        })
    }
}

/// The levels of the sound chip's voices, with those of an MMC5 after them.
fn with_cartridge(mut levels: Levels, chip: Option<&Mmc5>) -> Levels {
    if let Some(chip) = chip {
        levels[apu::VOICES.len()..].copy_from_slice(&chip.levels());
    }
    levels
}

/// Where a register is in [`Nes::last_stores`].
fn register_index(address: u16) -> Option<usize> {
    match address {
        0x2000..=0x3FFF => Some(usize::from(address & 7)),
        0x4000..=0x4017 => Some(usize::from(address - 0x4000) + 8),
        _ => None,
    }
}
