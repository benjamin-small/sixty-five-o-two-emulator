//! The emulated Commodore 64 and NES, for JavaScript.
//!
//! Everything Rust code can do with the library, JavaScript can do here. Each
//! chip is a property that gives a plain object with the same field names as
//! in Rust, and `change` puts values back:
//!
//! ```js
//! const c64 = new C64();
//! c64.loadProgram(programs()[0].file);
//! c64.runFrame();
//! c64.cpu.pc;                        // look
//! c64.change({ cpu: { a: 5 } });     // and touch
//! ```
//!
//! An `Nes` works the same way, and is made from a cartridge's file:
//!
//! ```js
//! const nes = new Nes(file);
//! nes.programWindows();              // which banks the processor sees
//! ```
//!
//! See the README next to this code for more.

mod c64;
mod console;
mod debug;
mod facts;
mod lessons;
mod nes;
mod notes;
mod shared;
mod state;
mod types;

use emu6502_c64::machine::cpu::Instruction;
use emu6502_c64::machine::Condition;
use emu6502_roms::{Computer, Controls, PROGRAMS};
use serde::{Deserialize, Serialize};
use state::to_js;
use wasm_bindgen::prelude::*;

pub use c64::{key_for_character, JsC64};
pub use lessons::{lessons, read_lesson, JsAttempt};
pub use nes::JsNes;
pub use notes::{check_name, read_notes, write_notes};

/// Runs once when the module loads, so that a crash in here reaches the
/// browser's console with a message.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

fn error(message: impl ToString) -> JsError {
    JsError::new(&message.to_string())
}

/// Read a condition for a breakpoint, such as `x = 5` or `lives < 2`. Numbers
/// are hexadecimal. Throws an `Error` that says what is wrong with it.
#[wasm_bindgen(js_name = parseCondition, unchecked_return_type = "Condition")]
pub fn parse_condition(
    text: &str,
    #[wasm_bindgen(unchecked_param_type = "Label[] | undefined")] names: JsValue,
) -> Result<JsValue, JsError> {
    #[derive(Deserialize)]
    struct Label {
        address: u16,
        name: String,
    }
    let names: Vec<Label> = if names.is_undefined() {
        Vec::new()
    } else {
        serde_wasm_bindgen::from_value(names).map_err(error)?
    };
    let find = |wanted: &str| {
        let mut names = names.iter();
        let found = names.find(|label| label.name.eq_ignore_ascii_case(wanted));
        found.map(|label| label.address)
    };
    let condition = Condition::parse(text, find).map_err(error)?;
    Ok(debug::condition_to_js(condition))
}

/// An instruction, ready to print.
#[derive(Serialize)]
pub(crate) struct Line {
    address: u16,
    #[serde(with = "serde_bytes")]
    bytes: Vec<u8>,
    text: String,
    undocumented: bool,
}

impl From<Instruction> for Line {
    fn from(instruction: Instruction) -> Self {
        Self {
            address: instruction.address,
            bytes: instruction.bytes().collect(),
            text: instruction.to_string(),
            undocumented: instruction.opcode.undocumented,
        }
    }
}

/// The bundled programs, ready to load.
#[wasm_bindgen(unchecked_return_type = "Program[]")]
pub fn programs() -> JsValue {
    #[derive(Serialize)]
    struct Label {
        address: u16,
        #[serde(skip_serializing_if = "Option::is_none")]
        bank: Option<u16>,
        name: &'static str,
        code: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        size: Option<u16>,
    }
    #[derive(Serialize)]
    struct Program {
        id: &'static str,
        name: &'static str,
        description: &'static str,
        computer: &'static str,
        #[serde(with = "serde_bytes")]
        file: &'static [u8],
        labels: Vec<Label>,
        suggestions: &'static [&'static str],
        controls: &'static str,
    }
    let labels = |program: &emu6502_roms::Program| {
        let labels = program.names().map(|it| Label {
            address: it.address,
            bank: it.bank,
            name: it.name,
            code: it.size.is_none(),
            size: it.size,
        });
        labels.collect()
    };
    let programs = PROGRAMS.iter().map(|program| Program {
        id: program.id,
        name: program.name,
        description: program.description,
        computer: match program.computer {
            Computer::C64 => "c64",
            Computer::Nes => "nes",
        },
        file: program.file,
        labels: labels(program),
        suggestions: program.suggestions,
        controls: match program.controls {
            Controls::Joystick => "joystick",
            Controls::Keyboard => "keyboard",
            Controls::Controller => "controller",
        },
    });
    to_js(&programs.collect::<Vec<_>>())
}

/// The red, green and blue of each color, by its number: 16 for the C64, or the
/// NES's 64.
#[wasm_bindgen(unchecked_return_type = "[number, number, number][]")]
pub fn palette(
    #[wasm_bindgen(unchecked_param_type = "\"c64\" | \"nes\" | undefined")] computer: Option<
        String,
    >,
) -> Result<JsValue, JsError> {
    match computer.as_deref() {
        None | Some("c64") => Ok(to_js(&emu6502_c64::PALETTE)),
        Some("nes") => Ok(to_js(&&emu6502_nes::PALETTE[..64])),
        Some(other) => Err(error(format!("there is no computer called \"{other}\""))),
    }
}
