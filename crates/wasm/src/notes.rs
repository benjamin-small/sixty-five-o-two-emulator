//! Names and comments that people give to addresses, for JavaScript.

use emu6502_c64::machine::{self, Note, NoteKind, Notes};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::{error, to_js};

/// A note as JavaScript has it. With a name, it is a `Label` too.
#[derive(Serialize, Deserialize)]
struct JsNote {
    address: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bank: Option<u16>,
    #[serde(default)]
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    code: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<u16>,
    #[serde(default)]
    comment: String,
}

impl From<Note> for JsNote {
    fn from(note: Note) -> Self {
        let (code, size) = match note.kind {
            NoteKind::Unknown => (None, None),
            NoteKind::Code => (Some(true), None),
            NoteKind::Bytes(size) => (Some(false), Some(size)),
        };
        JsNote {
            address: note.address,
            bank: note.bank,
            name: note.name,
            code,
            size,
            comment: note.comment,
        }
    }
}

impl From<JsNote> for Note {
    fn from(note: JsNote) -> Self {
        Note {
            address: note.address,
            bank: note.bank,
            name: note.name,
            kind: match (note.code, note.size) {
                (Some(true), _) => NoteKind::Code,
                (_, Some(size)) => NoteKind::Bytes(size),
                _ => NoteKind::Unknown,
            },
            comment: note.comment,
        }
    }
}

/// Read a file of names and comments, one to a line, as the page saves them and `emu6502 debug
/// --names` reads them. Throws an `Error` that says which line is wrong, and why.
#[wasm_bindgen(js_name = readNotes, unchecked_return_type = "Note[]")]
pub fn read_notes(text: &str) -> Result<JsValue, JsError> {
    let notes = Notes::parse(text).map_err(error)?.all;
    Ok(to_js(
        &notes.into_iter().map(JsNote::from).collect::<Vec<_>>(),
    ))
}

/// The text of such a file.
#[wasm_bindgen(js_name = writeNotes)]
pub fn write_notes(
    #[wasm_bindgen(unchecked_param_type = "Note[]")] notes: JsValue,
) -> Result<String, JsError> {
    let notes: Vec<JsNote> = serde_wasm_bindgen::from_value(notes).map_err(error)?;
    let all = notes.into_iter().map(Note::from).collect();
    Ok(Notes { all }.to_string())
}

/// What is wrong with a name that someone wants to give an address, in words, or `undefined` if
/// they can use it. It doesn't know which names are taken.
#[wasm_bindgen(js_name = checkName)]
pub fn check_name(name: &str) -> Option<String> {
    machine::check_name(name)
        .err()
        .map(|error| error.to_string())
}
