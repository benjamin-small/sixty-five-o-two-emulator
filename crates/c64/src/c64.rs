//! The whole machine.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use emu6502_machine::cpu::{Bus, BusCycle, Cpu};
use emu6502_machine::{Activity, Machine, Region, Screen};

use crate::cia::Cia;
use crate::keyboard::{Joystick, Keyboard};
use crate::memory::{regions, ProcessorPort, Roms, Shown};
use crate::vic::{Vic, VideoMemory, HEIGHT, PALETTE, WIDTH};

/// How many clock cycles a European C64 runs each second.
pub const CYCLES_PER_SECOND: u64 = 985_248;

/// The sound chip's registers at `$D400`. They remember what was written, but
/// make no sound yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sid {
    /// The registers, as programs last wrote them.
    pub registers: [u8; 32],
}

impl Sid {
    fn peek(&self, register: u8) -> u8 {
        match register & 0x1F {
            // The paddles, with none plugged in.
            0x19 | 0x1A => 0xFF,
            _ => 0,
        }
    }

    /// Whether a write starts a note: each of the three voices has a control
    /// register whose lowest bit does that.
    fn starts_note(register: u8, value: u8) -> bool {
        matches!(register & 0x1F, 0x04 | 0x0B | 0x12) && value & 0x01 != 0
    }
}

/// Hardware a program has tried to use that isn't emulated yet. Set a field
/// back to false to forget it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unsupported {
    /// It started a note.
    pub sound: bool,
}

impl Unsupported {
    /// The names of what was used, for showing to people.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.sound.then_some("sound").into_iter()
    }
}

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
    /// What the program has tried to use that isn't emulated.
    pub unsupported: Unsupported,
    /// What the processor has been touching.
    pub activity: Activity,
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
            unsupported: Unsupported::default(),
            activity: Activity::default(),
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

/// How the processor reaches everything else.
impl Bus for C64 {
    fn read(&mut self, address: u16) -> u8 {
        let register = address as u8;
        if self.is_chip(address) {
            match address & 0x0F00 {
                0x0000..=0x0300 => return self.vic.read(register),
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

    fn write(&mut self, address: u16, value: u8) {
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
                    self.sid.registers[register as usize & 0x1F] = value;
                    self.unsupported.sound |= Sid::starts_note(register, value);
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

/// How the processor reaches everything else while the video chip has the bus.
/// It is paused, and the chips can't hear it, so its reads have no effect.
struct CutOff<'a>(&'a mut C64);

impl Bus for CutOff<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.0.peek(address)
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

        self.cpu.irq = self.vic.interrupting() || self.cia1.interrupting;
        self.cpu.nmi = self.cia2.interrupting || self.keyboard.restore;
        self.cpu.rdy = !self.vic.wants_bus();

        // To the processor, the rest of the machine is its bus. Take it out
        // for a moment so that both can be changed.
        let mut cpu = core::mem::take(&mut self.cpu);
        let cut_off = self.vic.has_bus();
        let cycle = if cut_off {
            cpu.tick(&mut CutOff(self))
        } else {
            cpu.tick(self)
        };
        self.cpu = cpu;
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
        self.sid = Sid::default();
        self.cia1 = Cia::default();
        self.cia2 = Cia::default();
        self.unsupported = Unsupported::default();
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
        self.write(address, value);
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
