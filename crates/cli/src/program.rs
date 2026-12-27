//! Reading program files.

use std::error::Error;
use std::fs;

use emu6502_machine::FlatMachine;

use crate::ProgramArgs;

const DEFAULT_LOAD_ADDRESS: u16 = 0x0600;

/// A program loaded into a machine that is ready to run it.
pub struct Loaded {
    pub machine: FlatMachine,
    /// Where the program was loaded.
    pub address: u16,
    /// How many bytes it has.
    pub len: usize,
}

pub fn load(args: &ProgramArgs) -> Result<Loaded, Box<dyn Error>> {
    let name = args.file.display();
    let bytes = fs::read(&args.file).map_err(|error| format!("cannot read {name}: {error}"))?;
    let is_prg = args
        .file
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("prg"));

    let (address, program) = if is_prg {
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
