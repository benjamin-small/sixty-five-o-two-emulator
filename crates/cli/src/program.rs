//! Reading program files.

use std::error::Error;
use std::fs;
use std::path::Path;

use emu6502_c64::{Roms, C64};
use emu6502_machine::{FlatMachine, Machine, Notes};
use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::Nes;
use emu6502_roms::{open_roms, Program, PROGRAMS};

use crate::video::Video;
use crate::{MachineArgs, MachineKind, ProgramArgs, RomArgs};

const DEFAULT_LOAD_ADDRESS: u16 = 0x0600;

/// Refuse to save a picture or sound over the program it comes from, or a ROM or input that was
/// given with it, whatever name or path it goes by.
pub fn check_not_replaced(
    program: &Path,
    roms: &RomArgs,
    input: Option<&Path>,
    output: &Path,
) -> Result<(), Box<dyn Error>> {
    // If this fails, one of them isn't there yet, so nothing is replaced.
    let is_target = |file: &Path| same_file::is_same_file(file, output).unwrap_or(false);
    let mut roms = [&roms.kernal, &roms.basic, &roms.characters]
        .into_iter()
        .flatten();
    let what = if is_target(program) {
        "the program itself"
    } else if roms.any(|rom| is_target(rom)) {
        "a ROM that it reads"
    } else if input.is_some_and(is_target) {
        "the program's input"
    } else {
        return Ok(());
    };
    Err(format!("{} is {what}. Save to another file", output.display()).into())
}

/// A machine with a program ready to run, whichever kind it is.
pub struct Target<M: ?Sized = dyn Video> {
    pub machine: Box<M>,
    /// Whether the machine can interrupt the program by itself. If it can, an
    /// instruction that jumps to itself is waiting rather than stuck.
    pub interrupts: bool,
    /// Which of the bundled programs it is running, if it is one.
    pub ours: Option<&'static Program>,
}

/// Forget which kind of machine it is.
impl<M: Video + 'static> From<Target<M>> for Target {
    fn from(target: Target<M>) -> Self {
        Target {
            machine: target.machine,
            interrupts: target.interrupts,
            ours: target.ours,
        }
    }
}

/// Start the machine the user chose and load a program into it.
pub fn start(program: &ProgramArgs, args: &MachineArgs) -> Result<Target, Box<dyn Error>> {
    Ok(match args.kind(program) {
        MachineKind::Flat => start_flat(program, args)?.into(),
        MachineKind::C64 => start_c64(program, args)?.into(),
        MachineKind::Nes => start_nes(program, args)?.into(),
    })
}

/// The bundled program that a file is a copy of, unless it goes somewhere else in memory.
fn find_ours(args: &ProgramArgs) -> Result<Option<&'static Program>, Box<dyn Error>> {
    if args.load.is_some() {
        return Ok(None);
    }
    let file = read(&args.file)?;
    Ok(PROGRAMS.iter().find(|program| program.file == file))
}

/// Start the flat machine with a program in it.
pub fn start_flat(
    program: &ProgramArgs,
    args: &MachineArgs,
) -> Result<Target<FlatMachine>, Box<dyn Error>> {
    if args.roms.any() {
        return Err("ROM files are only for the C64. Add --machine c64".into());
    }
    Ok(Target {
        machine: Box::new(load(program)?.machine),
        interrupts: false,
        ours: find_ours(program)?,
    })
}

/// Start a C64 with a program in it.
pub fn start_c64(program: &ProgramArgs, args: &MachineArgs) -> Result<Target<C64>, Box<dyn Error>> {
    Ok(Target {
        machine: Box::new(load_c64(program, &args.roms)?),
        interrupts: true,
        ours: find_ours(program)?,
    })
}

/// Start an NES with a cartridge in it.
pub fn start_nes(program: &ProgramArgs, args: &MachineArgs) -> Result<Target<Nes>, Box<dyn Error>> {
    if args.roms.any() {
        return Err("ROM files are only for the C64. Add --machine c64".into());
    }
    Ok(Target {
        machine: Box::new(load_nes(program)?),
        interrupts: true,
        ours: find_ours(program)?,
    })
}

/// Read a `.nes` file.
pub fn cartridge(file: &Path) -> Result<Cartridge, Box<dyn Error>> {
    let cartridge = Cartridge::from_file(&read(file)?);
    cartridge.map_err(|error| format!("cannot use {}: {error}", file.display()).into())
}

/// Switch on an NES, up to its cartridge's first instruction.
pub fn load_nes(args: &ProgramArgs) -> Result<Nes, Box<dyn Error>> {
    if args.load.is_some() {
        return Err("a cartridge is always in the same place, so --load can't move it".into());
    }
    let mut nes = Nes::new(cartridge(&args.file)?);
    nes.step_instruction();
    if let Some(start) = args.start {
        nes.cpu.jump_to(start);
    }
    Ok(nes)
}

/// Part of a machine's memory, to list as assembly.
pub struct Listed {
    pub machine: Box<dyn Machine>,
    /// Where it starts.
    pub address: u16,
    /// How many bytes it has.
    pub len: usize,
}

/// Find what `disasm` lists: a whole program, or what is in view of one bank.
pub fn list(args: &ProgramArgs, bank: Option<u16>) -> Result<Listed, Box<dyn Error>> {
    if !is_nes(&args.file) {
        if bank.is_some() {
            return Err("only .nes files have banks".into());
        }
        let loaded = load(args)?;
        return Ok(Listed {
            machine: Box::new(loaded.machine),
            address: loaded.address,
            len: loaded.len,
        });
    }
    let mut nes = load_nes(args)?;
    let mut listed = (0x8000, 0x8000);
    if let Some(bank) = bank {
        let last = nes.cartridge.program_banks() - 1;
        let window = nes.cartridge.show_bank(bank);
        let window = window.ok_or(format!("this cartridge has banks 0 to {last}"))?;
        listed = (window.start, window.size);
    }
    Ok(Listed {
        machine: Box::new(nes),
        address: listed.0,
        len: listed.1,
    })
}

/// A program loaded into the flat machine.
pub struct Loaded {
    pub machine: FlatMachine,
    /// Where the program was loaded.
    pub address: u16,
    /// How many bytes it has.
    pub len: usize,
}

/// Load a program into the flat machine.
pub fn load(args: &ProgramArgs) -> Result<Loaded, Box<dyn Error>> {
    let name = args.file.display();
    let bytes = read(&args.file)?;

    let (address, program) = if is_prg(&args.file) {
        let [low, high, program @ ..] = &bytes[..] else {
            return Err(format!("{name} is too short to be a .prg file").into());
        };
        (u16::from_le_bytes([*low, *high]), program)
    } else {
        (DEFAULT_LOAD_ADDRESS, &bytes[..])
    };
    let address = args.load.unwrap_or(address);

    let mut machine = FlatMachine::with_program(address, program)
        .map_err(|error| format!("cannot load {name}: {error}"))?;
    if let Some(start) = args.start {
        machine.cpu.jump_to(start);
    }
    Ok(Loaded {
        machine,
        address,
        len: program.len(),
    })
}

/// Load a program into a C64 that has started up.
pub fn load_c64(args: &ProgramArgs, roms: &RomArgs) -> Result<C64, Box<dyn Error>> {
    let name = args.file.display();
    let mut bytes = read(&args.file)?;
    match args.load.map(u16::to_le_bytes) {
        Some(address) if is_prg(&args.file) && bytes.len() >= 2 => {
            bytes[..2].copy_from_slice(&address);
        }
        Some(address) if !is_prg(&args.file) => {
            bytes.splice(..0, address);
        }
        None if !is_prg(&args.file) => {
            return Err(
                format!("{name} is not a .prg file, so say where it goes with --load").into(),
            )
        }
        _ => {}
    }

    let mut c64 = C64::new(read_roms(roms)?);
    c64.load_program(&bytes)
        .map_err(|error| format!("cannot load {name}: {error}"))?;
    if let Some(start) = args.start {
        c64.cpu.jump_to(start);
    }
    // Count from the program's first instruction, not from switching on.
    c64.cpu.cycles = 0;
    c64.sid.writes.clear();
    Ok(c64)
}

/// The bundled ROMs, with any the user supplied in their place.
fn read_roms(args: &RomArgs) -> Result<Roms, Box<dyn Error>> {
    let mut roms = open_roms();
    for (file, size, rom) in [
        (&args.kernal, 0x2000, &mut roms.kernal),
        (&args.basic, 0x2000, &mut roms.basic),
        (&args.characters, 0x1000, &mut roms.characters),
    ] {
        let Some(file) = file else { continue };
        let bytes = read(file)?;
        if bytes.len() != size {
            let (name, actual) = (file.display(), bytes.len());
            return Err(format!("{name} is {actual} bytes, but this ROM has {size}").into());
        }
        *rom = Some(bytes);
    }
    Ok(roms)
}

/// Read a file of names and comments.
pub fn read_notes(file: &Path) -> Result<Notes, String> {
    let name = file.display();
    let text = String::from_utf8(read(file)?).map_err(|_| format!("{name} is not a text file"))?;
    Notes::parse(&text).map_err(|error| format!("cannot use {name}: {error}"))
}

pub fn read(file: &Path) -> Result<Vec<u8>, String> {
    fs::read(file).map_err(|error| format!("cannot read {}: {error}", file.display()))
}

fn is_prg(file: &Path) -> bool {
    has_extension(file, "prg")
}

/// Whether a file is an NES cartridge, going by its name.
pub fn is_nes(file: &Path) -> bool {
    has_extension(file, "nes")
}

pub fn has_extension(file: &Path, expected: &str) -> bool {
    file.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
}

/// A hexadecimal address, with or without `$` or `0x`.
pub fn parse_address(text: &str) -> Result<u16, String> {
    let digits = text
        .strip_prefix('$')
        .or_else(|| text.strip_prefix("0x"))
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u16::from_str_radix(digits, 16)
        .map_err(|_| format!("'{text}' is not a hexadecimal address from 0000 to FFFF"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_can_be_written_three_ways() {
        for text in ["0600", "$0600", "0x0600", "600"] {
            assert_eq!(parse_address(text), Ok(0x0600));
        }
        assert!(parse_address("10000").is_err());
        assert!(parse_address("pizza").is_err());
    }
}
