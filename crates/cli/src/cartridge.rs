//! What is in an NES cartridge, and which banks of it are showing.

use std::io::{self, Write};

use emu6502_c64::C64;
use emu6502_machine::FlatMachine;
use emu6502_nes::cartridge::{Board, Cartridge, Chip, Mirroring, Window};
use emu6502_nes::Nes;
use serde_json::{json, Value};

use crate::format;

/// A machine that may have a cartridge with banks to switch.
pub trait Banks {
    /// What the explanations call this computer.
    const COMPUTER: &'static str;

    /// The cartridge's board, which hears what a program stores in the cartridge.
    fn board(&self) -> Option<&Board> {
        None
    }

    /// What a register has led to, if that takes more than the byte that was last stored there.
    fn led_to(&self, _address: u16) -> Option<String> {
        None
    }

    /// What is showing where, and what changed lately.
    fn banks(&self) -> Option<String> {
        None
    }

    /// Where a program's file has the byte that it put at an address, going by what is
    /// showing now. A `.prg` starts with the address of its first byte.
    fn offset_in(&self, file: &[u8], address: u16) -> Option<usize> {
        let start = u16::from_le_bytes([*file.first()?, *file.get(1)?]);
        let offset = usize::from(address.checked_sub(start)?) + 2;
        (offset < file.len()).then_some(offset)
    }
}

impl Banks for FlatMachine {
    const COMPUTER: &'static str = "flat";
}
impl Banks for C64 {
    const COMPUTER: &'static str = "c64";
}
impl Banks for Nes {
    const COMPUTER: &'static str = "nes";

    fn board(&self) -> Option<&Board> {
        Some(&self.cartridge.board)
    }

    /// Two of the video chip's take a pair of bytes, and a slide changes a pulse's pitch.
    fn led_to(&self, address: u16) -> Option<String> {
        match (address, address & 7) {
            (0x4002 | 0x4003 | 0x4006 | 0x4007, _) => {
                let voice = &self.apu.voices[usize::from(address - 0x4000) / 4];
                let now = voice.registers[usize::from(address & 3)];
                let told = emu6502_machine::Machine::register_at(self, address)?.stored?;
                (now != told).then(|| format!("A slide has changed that to {now:02X}."))
            }
            (0x2000..=0x3FFF, 5) => {
                let (across, down) = self.ppu.starts_at();
                Some(format!(
                    "The next picture starts {across} dots across and {down} down."
                ))
            }
            (0x2000..=0x3FFF, 6 | 7) => Some(format!(
                "The video chip's address is {:04X}.",
                self.ppu.address & 0x3FFF
            )),
            _ => None,
        }
    }

    /// A `.nes` has 16 bytes that describe it, then its banks.
    fn offset_in(&self, _file: &[u8], address: u16) -> Option<usize> {
        let windows = self.cartridge.program_windows();
        let mut windows = windows.iter().filter(|it| it.chip == Chip::ProgramRom);
        let window = windows.find(|it| it.contains(address))?;
        Some(16 + window.offset + usize::from(address - window.start))
    }

    fn banks(&self) -> Option<String> {
        let mut lines = windows(&self.cartridge);
        let recent = self.cartridge.switches.iter().rev().take(8).rev();
        let switches: Vec<String> = recent
            .map(|it| {
                let (from, to) = (it.from, it.window.bank);
                let banks = if is_program(it.window.chip) {
                    format!("bank {from} to {to}")
                } else if it.from_chip == it.window.chip {
                    format!("picture bank {from} to {to}")
                } else {
                    format!(
                        "{} {from} to {} {to}",
                        name(it.from_chip),
                        name(it.window.chip)
                    )
                };
                format!(
                    "  {:>10}  {banks} at {:04X}, by {}",
                    it.cycle,
                    it.window.start,
                    format::place(it.instruction_bank, it.instruction),
                )
            })
            .collect();
        if !switches.is_empty() {
            lines.push("The latest switches, by clock cycle:".into());
            lines.extend(switches);
        }
        Some(lines.join("\n"))
    }
}

fn is_program(chip: Chip) -> bool {
    matches!(chip, Chip::ProgramRom | Chip::ProgramRam)
}

fn name(chip: Chip) -> &'static str {
    match chip {
        Chip::ProgramRom => "program ROM",
        Chip::ProgramRam => "program RAM",
        Chip::PictureRom => "picture ROM",
        Chip::PictureRam => "picture RAM",
    }
}

fn size_of(cartridge: &Cartridge, chip: Chip) -> usize {
    match chip {
        Chip::ProgramRom => cartridge.prg_rom.len(),
        Chip::ProgramRam => cartridge.prg_ram.len(),
        Chip::PictureRom => cartridge.chr_rom.len(),
        Chip::PictureRam => cartridge.chr_ram.len(),
    }
}

/// `8 KB`, or bytes for less than one.
fn size(bytes: usize) -> String {
    match bytes % 1024 {
        0 => format!("{} KB", bytes / 1024),
        _ => format!("{bytes} bytes"),
    }
}

fn arrangement(mirroring: Mirroring) -> &'static str {
    match mirroring {
        Mirroring::Horizontal => "one above the other",
        Mirroring::Vertical => "side by side",
        Mirroring::FirstOnly => "only the first",
        Mirroring::SecondOnly => "only the second",
        Mirroring::FourScreens => "four different ones",
        Mirroring::Chosen => "chosen by the program, one by one",
    }
}

fn windows(cartridge: &Cartridge) -> Vec<String> {
    let describe = |window: Window| {
        let last = window.start as usize + window.size - 1;
        let banks = size_of(cartridge, window.chip) / window.size;
        let which = match banks {
            0 | 1 => "all of it".into(),
            _ => format!("bank {} of 0-{}", window.bank, banks - 1),
        };
        let always = if window.fixed && banks > 1 {
            ", always"
        } else {
            ""
        };
        let chip = name(window.chip);
        format!("  {:04X}-{last:04X}  {chip}, {which}{always}", window.start)
    };
    let (sprites, background) = (cartridge.picture_windows(), cartridge.background_windows());
    let mut views = vec![("The processor sees:", cartridge.program_windows())];
    if sprites == background {
        views.push(("The video chip sees:", sprites));
    } else {
        views.push(("Sprites see:", sprites));
        views.push(("The background sees:", background));
    }
    let list = |(who, windows): (&str, Vec<Window>)| {
        let lines = windows.into_iter().map(describe);
        [who.to_string()]
            .into_iter()
            .chain(lines)
            .collect::<Vec<_>>()
    };
    views.into_iter().flat_map(list).collect()
}

fn window_json(window: &Window) -> Value {
    json!({
        "start": window.start,
        "size": window.size,
        "chip": name(window.chip),
        "bank": window.bank,
        "offset": window.offset,
        "fixed": window.fixed,
    })
}

/// `emu6502 cartridge`.
pub fn describe(cartridge: &Cartridge, json: bool, out: &mut impl Write) -> io::Result<()> {
    let board = &cartridge.board;
    if json {
        let list = |windows: Vec<Window>| windows.iter().map(window_json).collect::<Vec<_>>();
        let facts = json!({
            "board": board.name(),
            "mapper": board.mapper(),
            "program_rom": cartridge.prg_rom.len(),
            "program_ram": cartridge.prg_ram.len(),
            "picture_rom": cartridge.chr_rom.len(),
            "picture_ram": cartridge.chr_ram.len(),
            "battery": cartridge.battery,
            "screens": arrangement(cartridge.mirroring()),
            "program_windows": list(cartridge.program_windows()),
            "picture_windows": list(cartridge.picture_windows()),
            "background_windows": list(cartridge.background_windows()),
        });
        return writeln!(out, "{facts}");
    }
    writeln!(out, "{} board (mapper {})", board.name(), board.mapper())?;
    for (chip, bank) in [
        (Chip::ProgramRom, board.program_bank_size()),
        (Chip::ProgramRam, 8 * 1024),
        (Chip::PictureRom, board.picture_bank_size()),
        (Chip::PictureRam, board.picture_bank_size()),
    ] {
        let bytes = size_of(cartridge, chip);
        if bytes == 0 {
            continue;
        }
        let banks = match bytes / bank {
            0 | 1 => String::new(),
            banks => format!(", in {banks} banks of {}", size(bank)),
        };
        let kept = if chip == Chip::ProgramRam && cartridge.battery {
            ", kept by a battery"
        } else {
            ""
        };
        writeln!(out, "  {} of {}{banks}{kept}", size(bytes), name(chip))?;
    }
    if matches!(board, Board::Mmc5(_)) {
        let own = size(cartridge.extra_screens.len());
        writeln!(out, "  {own} of memory inside its chip")?;
    }
    let screens = arrangement(cartridge.mirroring());
    writeln!(out, "  Its background screens are {screens}")?;
    writeln!(out, "When it is switched on")?;
    for line in windows(cartridge) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}
