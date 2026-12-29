//! Loading programs and starting them.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use emu6502_machine::{LoadError, Machine};

use crate::text::character;
use crate::{C64, CYCLES_PER_SECOND};

/// Why a program could not be loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    /// It is too short to hold a load address.
    TooShort,
    /// It would run past the end of memory.
    TooLong(LoadError),
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProgramError::TooShort => write!(f, "too short to be a .prg file"),
            ProgramError::TooLong(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ProgramError {}

impl C64 {
    /// Load the contents of a `.prg` file and get ready to run it. Returns the
    /// address it starts at.
    ///
    /// The first two bytes say where it loads. Most C64 programs begin with a
    /// line of BASIC such as `10 SYS 2064`; those start at that address, and
    /// others where they were loaded.
    ///
    /// With a KERNAL, this first lets the machine start up, as a real one must
    /// before you can load anything. If the program returns, it goes back to
    /// the prompt.
    ///
    /// A program loaded where a ROM or the chips are showing would be hidden
    /// from the processor, so if one starts there, this switches them out. It
    /// can't return to the prompt, which needs them.
    pub fn load_program(&mut self, prg: &[u8]) -> Result<u16, ProgramError> {
        let [low, high, program @ ..] = prg else {
            return Err(ProgramError::TooShort);
        };
        let address = u16::from_le_bytes([*low, *high]);
        if address as usize + program.len() > 0x10000 {
            return Err(ProgramError::TooLong(LoadError {
                address,
                len: program.len(),
            }));
        }
        if self.roms.kernal.is_some() {
            self.wait_for_prompt();
            // Finish what the KERNAL is doing, but not inside an interrupt.
            self.run_until(CYCLES_PER_SECOND, |c64| {
                c64.cpu.next_instruction().is_some() && !c64.cpu.flags.interrupt_disable
            });
            // Leave a return address for the program's final RTS.
            let [low, high] = self.cpu.pc.wrapping_sub(1).to_le_bytes();
            for byte in [high, low] {
                self.ram[0x0100 | self.cpu.sp as usize] = byte;
                self.cpu.sp = self.cpu.sp.wrapping_sub(1);
            }
        } else {
            self.cpu.sp = 0xFF;
            self.cpu.flags.interrupt_disable = true;
        }

        // Straight into RAM, whatever is showing in front of it.
        let start = address as usize;
        self.ram[start..start + program.len()].copy_from_slice(program);
        if address == 0x0801 {
            // Tell BASIC and the program where the program ends.
            let [low, high] = address.wrapping_add(program.len() as u16).to_le_bytes();
            for pointer in [0x2D, 0x2F, 0x31, 0xAE] {
                self.ram[pointer] = low;
                self.ram[pointer + 1] = high;
            }
        }
        self.unsupported = Default::default();
        let start = match sys_address(address, program) {
            Some(start) => start,
            None => {
                self.uncover(address);
                address
            }
        };
        self.cpu.jump_to(start);
        Ok(start)
    }

    /// Switch out whatever hides the RAM at an address from the processor.
    fn uncover(&mut self, address: u16) {
        let pins = match address {
            0xA000..=0xBFFF => 0b110, // BASIC out
            0xD000..=0xDFFF => 0b100, // Everything out
            0xE000..=0xFFFF => 0b101, // BASIC and KERNAL out
            _ => return,
        };
        self.port.write(0, self.port.direction | 0b111);
        self.port.write(1, self.port.data & !0b111 | pins);
        if !self.port.shows_kernal() {
            // It took its interrupt handler with it.
            self.cpu.flags.interrupt_disable = true;
        }
    }

    /// Run until the KERNAL has started up and shows `READY.`, for at most 10
    /// seconds of the machine's time. Returns whether it did.
    pub fn wait_for_prompt(&mut self) -> bool {
        for _ in 0..500 {
            // The prompt is there once it is waiting for a key, which it
            // shows by letting the cursor blink.
            let blinking = self.ram[0xCC] == 0;
            if blinking && self.text().iter().any(|row| row.starts_with("READY.")) {
                return true;
            }
            self.run_frame(|_| false);
        }
        false
    }

    /// The text on the screen: 25 rows of 40 characters, all spaces if the
    /// screen is switched off. Rows that show a bitmap are spaces too. Programs
    /// with their own character shapes may not read as text.
    pub fn text(&self) -> Vec<String> {
        if !self.vic.shows_text() {
            return vec![" ".repeat(40); 25];
        }
        let start = self.video_bank() + self.vic.screen_memory();
        let lower = self.vic.character_memory() & 0x0800 != 0;
        self.ram[start as usize..]
            .chunks(40)
            .zip(self.vic.bitmap_rows)
            .map(|(row, is_bitmap)| {
                let read = |&code| {
                    if is_bitmap {
                        ' '
                    } else {
                        character(code, lower)
                    }
                };
                row.iter().map(read).collect()
            })
            .collect()
    }
}

/// The address in a BASIC line such as `10 SYS 2064`, if that is how the
/// program begins.
fn sys_address(address: u16, program: &[u8]) -> Option<u16> {
    const SYS: u8 = 0x9E;
    // BASIC programs go at $0801. Four bytes come first: a link to the next
    // line, and the line number. BASIC works the link out again when it loads
    // a program, so all that matters is that its high byte isn't 0, which
    // would mean there are no lines.
    if address != 0x0801 || *program.get(1)? == 0 {
        return None;
    }
    let mut rest = program.get(4..)?.iter().copied();
    if rest.find(|&byte| byte != b' ')? != SYS {
        return None;
    }
    let digits: Vec<u8> = rest
        .skip_while(|byte| matches!(byte, b' ' | b'('))
        .take_while(u8::is_ascii_digit)
        .collect();
    core::str::from_utf8(&digits).ok()?.parse().ok()
}
