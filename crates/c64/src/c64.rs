//! The whole machine.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use emu6502_machine::cpu::{Bus, BusCycle, Cpu};
use emu6502_machine::{
    Activity, Filter, Levels, Machine, Region, Register, RegisterWrite, Screen, Sound, SoundVoice,
};

use crate::cia::Cia;
use crate::keyboard::{Joystick, Keyboard};
use crate::memory::{regions, ProcessorPort, Roms, Shown};
use crate::sid::{self, Sid};
use crate::vic::{Vic, VideoMemory, HEIGHT, PALETTE, WIDTH};

/// How many clock cycles a European C64 runs each second.
pub const CYCLES_PER_SECOND: u64 = 985_248;

/// A European Commodore 64.
///
/// Every chip is a public field. Read or change any of them between ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct C64 {
    /// The processor. Its `irq`, `nmi` and `rdy` lines are set by the other
    /// chips on every cycle.
    pub cpu: Cpu,
    /// All 65,536 bytes of memory, including those hidden behind ROMs and
    /// chips.
    pub ram: Box<[u8; 0x10000]>,
    /// The color of each place on the screen, at `$D800`. Only the low four
    /// bits of each byte exist.
    pub color_memory: [u8; 0x0400],
    /// The processor's own pins, which choose what it sees in memory.
    pub port: ProcessorPort,
    /// The video chip, at `$D000`.
    pub vic: Vic,
    /// The sound chip, at `$D400`.
    pub sid: Sid,
    /// The first timer chip, at `$DC00`. It also reads the keyboard and
    /// joysticks, and its interrupts can be ignored (IRQ).
    pub cia1: Cia,
    /// The second timer chip, at `$DD00`. It also chooses which 16K the video
    /// chip sees, and its interrupts cannot be ignored (NMI).
    pub cia2: Cia,
    /// The keyboard.
    pub keyboard: Keyboard,
    /// The joystick in port 1. It shares wires with the keyboard, so programs
    /// can mistake it for key presses.
    pub joystick1: Joystick,
    /// The joystick in port 2, which most games use.
    pub joystick2: Joystick,
    /// The system software.
    pub roms: Roms,
    /// What the sound chip plays, for an app to take.
    pub sound: Sound,
    /// What the processor has been touching.
    pub activity: Activity,
    /// Where the instruction in progress is.
    pub instruction: u16,
}

impl C64 {
    /// A C64 that has just been switched on. Its first cycles reset the
    /// processor, which then runs the KERNAL if there is one.
    pub fn new(roms: Roms) -> Self {
        let ram: Box<[u8]> = vec![0; 0x10000].into_boxed_slice();
        Self {
            cpu: Cpu::new(),
            ram: ram.try_into().expect("the length matches"),
            color_memory: [0; 0x0400],
            port: ProcessorPort::default(),
            vic: Vic::default(),
            sid: Sid::default(),
            cia1: Cia::default(),
            cia2: Cia::default(),
            keyboard: Keyboard::default(),
            joystick1: Joystick::default(),
            joystick2: Joystick::default(),
            roms,
            sound: Sound {
                // The parts between the chip and the socket at the back.
                filters: vec![Filter::below(16), Filter::above(16_000)],
                ..Sound::new(CYCLES_PER_SECOND as u32)
            },
            activity: Activity::default(),
            instruction: 0,
        }
    }

    /// Where the 16K the video chip sees starts: two pins of the second timer
    /// chip choose it.
    pub fn video_bank(&self) -> u16 {
        (!self.cia2.pins_a() as u16 & 0b11) << 14
    }

    /// The signals on the first timer chip's pins, which the keyboard and
    /// joysticks are wired to.
    fn keyboard_pins(&self) -> (u8, u8) {
        let columns = self.cia1.pins_a() & self.joystick2.signals();
        let rows = self.cia1.pins_b() & self.joystick1.signals();
        self.keyboard.settle(columns, rows)
    }

    /// The signals on the second timer chip's pins. Port A's top two listen to
    /// the disk drive's wires. With no drive connected they hear only the
    /// C64's own signals, which arrive inverted.
    fn serial_pins(&self) -> (u8, u8) {
        let sent = self.cia2.pins_a();
        let heard = !sent << 2 & 0xC0;
        (sent & 0x3F | heard, self.cia2.pins_b())
    }

    /// What the processor sees where there is a ROM in front of the RAM.
    fn rom_byte(&self, address: u16) -> Option<u8> {
        let (rom, start) = match address {
            0xA000..=0xBFFF if self.port.shows_basic() => (&self.roms.basic, 0xA000),
            0xD000..=0xDFFF if self.port.at_d000() == Shown::Characters => {
                (&self.roms.characters, 0xD000)
            }
            0xE000..=0xFFFF if self.port.shows_kernal() => (&self.roms.kernal, 0xE000),
            _ => return None,
        };
        rom.as_ref()?.get((address - start) as usize).copied()
    }

    /// Whether an address reaches a chip instead of memory.
    fn is_chip(&self, address: u16) -> bool {
        address & 0xF000 == 0xD000 && self.port.at_d000() == Shown::Chips
    }

    /// Color memory has only four bits per byte. The rest of the byte is
    /// whatever the video chip last read.
    fn color_byte(&self, address: u16) -> u8 {
        let color = self.color_memory[address as usize & 0x03FF];
        self.vic.last_read & 0xF0 | color & 0x0F
    }
}

impl C64 {
    /// Read a byte as a program does, which some chips react to.
    fn read(&mut self, address: u16) -> u8 {
        let register = address as u8;
        if self.is_chip(address) {
            match address & 0x0F00 {
                0x0000..=0x0300 => return self.vic.read(register),
                0x0400..=0x0700 => return self.sid.read(register),
                0x0C00 => {
                    let (a, b) = self.keyboard_pins();
                    return self.cia1.read(register, a, b);
                }
                0x0D00 => {
                    let (a, b) = self.serial_pins();
                    return self.cia2.read(register, a, b);
                }
                _ => {}
            }
        }
        self.peek(address)
    }

    /// `by` is where the instruction that does it is. An app has none.
    fn write_at(&mut self, address: u16, value: u8, cycle: u64, by: Option<u16>) {
        let register = address as u8;
        if address < 2 {
            self.port.write(address, value);
            // The write never reaches memory, which picks up whatever is left
            // on the wires.
            self.ram[address as usize] = self.vic.last_read;
        } else if !self.is_chip(address) {
            self.ram[address as usize] = value;
        } else {
            match address & 0x0F00 {
                0x0000..=0x0300 => self.vic.write(register, value),
                0x0400..=0x0700 => {
                    self.sid.remember(RegisterWrite {
                        cycle,
                        instruction: by,
                        instruction_bank: None,
                        address,
                        value,
                    });
                    self.sid.write(register, value);
                }
                0x0800..=0x0B00 => {
                    self.color_memory[address as usize & 0x03FF] = value & 0x0F;
                }
                0x0C00 => self.cia1.write(register, value),
                0x0D00 => self.cia2.write(register, value),
                _ => {}
            }
        }
    }
}

/// How the processor reaches everything else.
struct Wires<'a> {
    c64: &'a mut C64,
    cycle: u64,
}

impl Bus for Wires<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.c64.read(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        let by = Some(self.c64.instruction);
        self.c64.write_at(address, value, self.cycle, by);
    }
}

/// How the processor reaches everything else while the video chip has the bus.
/// It is paused, and the chips can't hear it, so its reads have no effect.
struct CutOff<'a>(Wires<'a>);

impl Bus for CutOff<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.c64.peek(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.0.write(address, value);
    }
}

impl Machine for C64 {
    fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    /// The other chips go first, then the processor. That order never changes,
    /// so the same start always gives the same result.
    fn tick(&mut self) -> BusCycle {
        let bank = self.video_bank();
        self.vic.tick(&VideoMemory {
            ram: &self.ram,
            characters: self.roms.characters.as_deref(),
            colors: &self.color_memory,
            bank,
        });
        self.cia1.tick();
        self.cia2.tick();
        self.sid.tick();
        let mix = |muted, filter: &mut _| self.sid.mix(muted, filter);
        self.sound.hear_mixed(self.sid.levels(), mix);

        self.cpu.irq = self.vic.interrupting() || self.cia1.interrupting;
        self.cpu.nmi = self.cia2.interrupting || self.keyboard.restore;
        self.cpu.rdy = !self.vic.wants_bus();

        // To the processor, the rest of the machine is its bus. Take it out
        // for a moment so that both can be changed.
        let mut cpu = core::mem::take(&mut self.cpu);
        let cut_off = self.vic.has_bus();
        let mut wires = Wires {
            cycle: cpu.cycles,
            c64: self,
        };
        let cycle = if cut_off {
            cpu.tick(&mut CutOff(wires))
        } else {
            cpu.tick(&mut wires)
        };
        self.cpu = cpu;
        if cycle.is_opcode_fetch {
            self.instruction = cycle.address;
        }
        let own_register = !cut_off && cycle.address & 0x0C00 == 0 && self.is_chip(cycle.address);
        self.vic.overhear(cycle.value, own_register);
        self.vic.note_wait(cycle.stalled);
        self.activity.record(cycle);
        cycle
    }

    /// Press the reset button. The chips start again; memory, the keyboard and
    /// the picture stay as they are.
    fn reset(&mut self) {
        self.cpu.reset();
        self.port = ProcessorPort::default();
        self.sid.reset();
        self.cia1 = Cia::default();
        self.cia2 = Cia::default();
    }

    /// The system also sends interrupts and much of its own work through
    /// addresses in RAM, and has a list of jumps for programs to call.
    fn code_hints(&self) -> Vec<u16> {
        const VECTORS: [u16; 3] = [0xFFFA, 0xFFFC, 0xFFFE];
        const JMP: u8 = 0x4C;
        const JMP_INDIRECT: u8 = 0x6C;
        let mut hints: Vec<u16> = VECTORS
            .into_iter()
            .chain((0x0314..0x0334).step_by(2))
            .map(|at| u16::from_le_bytes([self.peek(at), self.peek(at + 1)]))
            .collect();
        let jumps = (0xFF81..=0xFFF3).step_by(3);
        hints.extend(jumps.filter(|&at| matches!(self.peek(at), JMP | JMP_INDIRECT)));
        hints
    }

    /// The processor port and the chips can, and so can any address where a
    /// ROM or the chips may be switched in or out.
    fn can_change_by_itself(&self, address: u16) -> bool {
        matches!(address, 0..=1 | 0xA000..=0xBFFF | 0xD000..=0xFFFF)
    }

    /// The line being drawn and the timers' counts change on their own. Writing
    /// there sets which line to interrupt at, or what to count from. Writing over
    /// what sprites have touched does nothing.
    fn shows_writes(&self, address: u16) -> bool {
        let shows_something_else = match address {
            0xD000..=0xD3FF => matches!(address & 0x3F, 0x12 | 0x1E | 0x1F),
            0xDC00..=0xDDFF => matches!(address & 0x0F, 0x4..=0x7),
            _ => false,
        };
        !(shows_something_else && self.is_chip(address))
    }

    /// Reading what sprites have touched clears it, and each of those two
    /// registers shows in 16 places.
    ///
    /// Reading a timer chip's interrupt register clears it. Its clock's hours
    /// hold the time still for reading, and its tenths let it go again. Those
    /// also show in 16 places.
    fn read_changes(&self, read: u16, shown: u16) -> bool {
        let both_video_chip = [read, shown]
            .iter()
            .all(|at| (0xD000..=0xD3FF).contains(at));
        if both_video_chip {
            let (read_register, shown_register) = (read & 0x3F, shown & 0x3F);
            return matches!(read_register, 0x1E | 0x1F)
                && read_register == shown_register
                && self.is_chip(read);
        }
        let same_timer_chip = matches!(read, 0xDC00..=0xDDFF) && read & 0xFF00 == shown & 0xFF00;
        same_timer_chip
            && matches!(
                (read & 0x0F, shown & 0x0F),
                (0xD, 0xD) | (0x8 | 0xB, 0x8..=0xB)
            )
            && self.is_chip(read)
    }

    fn peek(&self, address: u16) -> u8 {
        if address < 2 {
            return match address {
                0 => self.port.direction,
                _ => self.port.read(),
            };
        }
        if !self.is_chip(address) {
            return self
                .rom_byte(address)
                .unwrap_or_else(|| self.ram[address as usize]);
        }
        let register = address as u8;
        match address & 0x0F00 {
            0x0000..=0x0300 => self.vic.peek(register),
            0x0400..=0x0700 => self.sid.peek(register),
            0x0800..=0x0B00 => self.color_byte(address),
            0x0C00 => {
                let (a, b) = self.keyboard_pins();
                self.cia1.peek(register, a, b)
            }
            0x0D00 => {
                let (a, b) = self.serial_pins();
                self.cia2.peek(register, a, b)
            }
            _ => self.vic.last_read,
        }
    }

    /// Change a byte directly. Where a ROM is showing, this changes the RAM
    /// underneath. Where a chip is showing, it sets the register's stored
    /// value and nothing else; to change what a chip is doing, use its fields.
    fn poke(&mut self, address: u16, value: u8) {
        if !self.is_chip(address) {
            match address {
                0 => self.port.direction = value,
                1 => self.port.data = value,
                _ => self.ram[address as usize] = value,
            }
            return;
        }
        let register = address as u8;
        match address & 0x0F00 {
            0x0000..=0x0300 => self.vic.registers[register as usize & 0x3F] = value,
            0x0400..=0x0700 => self.sid.registers[register as usize & 0x1F] = value,
            0x0800..=0x0B00 => self.color_memory[address as usize & 0x03FF] = value & 0x0F,
            0x0C00 => self.cia1.poke(register, value),
            0x0D00 => self.cia2.poke(register, value),
            _ => {}
        }
    }

    fn bus_read(&mut self, address: u16) -> u8 {
        self.read(address)
    }

    fn bus_write(&mut self, address: u16, value: u8) {
        self.write_at(address, value, self.cpu.cycles, None);
    }

    fn regions(&self) -> &[Region] {
        regions(&self.port, &self.roms)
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

    fn voices(&self) -> &[SoundVoice] {
        &sid::VOICES
    }

    fn levels_ahead(&self, apart: u32, count: usize) -> Vec<Levels> {
        let mut sid = self.sid.clone();
        let mut ahead = Vec::new();
        for _ in 0..count {
            ahead.push(sid.levels());
            for _ in 0..apart {
                sid.tick();
            }
        }
        ahead
    }

    /// The register of a chip, or of the processor's own port. A timer was last told what to start
    /// again from, and a timer chip's interrupts which of them are allowed. A clock keeps the alarm,
    /// which storing there sets if the program asked for that.
    ///
    /// ```
    /// use emu6502_c64::{Machine, Roms, C64};
    ///
    /// let mut c64 = C64::new(Roms::default());
    /// // Full volume. A program can't read that back, but you can.
    /// c64.bus_write(0xD418, 0x0F);
    /// let volume = c64.register_at(0xD418).unwrap();
    /// assert_eq!((volume.reads, volume.stored), (None, Some(0x0F)));
    /// ```
    fn register_at(&self, address: u16) -> Option<Register> {
        self.find_register(address)
    }

    fn screen(&self) -> Option<Screen<'_>> {
        Some(Screen {
            width: WIDTH,
            height: HEIGHT,
            pixels: &self.vic.picture,
            palette: &PALETTE,
            tints: &[],
            frame: self.vic.frame,
        })
    }
}
