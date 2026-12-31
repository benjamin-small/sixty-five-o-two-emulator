//! What there is to say about the processor, and what its instructions cost.

use emu6502_facts::cpu::Opcode;
use emu6502_facts::{now, Bits, Entry, Facts, Form, Kind, Measured};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::error;
use crate::state::{read_cpu, to_js};

/// Entries about the processor and the machines around it.
///
/// Their text isn't in this package's WebAssembly. It is in `crates/facts/text`, for a page to fetch
/// when it likes: `new Facts(text)`. Several files can go one after the other.
#[wasm_bindgen(js_name = Facts)]
pub struct JsFacts(Facts);

#[wasm_bindgen(js_class = Facts)]
impl JsFacts {
    /// Read entries. Throws an `Error` that names the line of a mistake.
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<JsFacts, JsError> {
        Facts::read(text).map(Self).map_err(error)
    }

    /// All of them, in order.
    #[wasm_bindgen(getter, unchecked_return_type = "Entry[]")]
    pub fn entries(&self) -> JsValue {
        to_js(
            &self
                .0
                .entries
                .iter()
                .map(EntryState::from)
                .collect::<Vec<_>>(),
        )
    }

    /// The entry with this id or name, such as `flag/z`, `z` or `The zero page`. Null if there is
    /// none.
    #[wasm_bindgen(unchecked_return_type = "Entry | null")]
    pub fn entry(&self, name: &str) -> JsValue {
        to_js(&self.0.entry(name).map(EntryState::from))
    }

    /// Every entry with all of these words in it, the best first.
    #[wasm_bindgen(unchecked_return_type = "Entry[]")]
    pub fn search(&self, words: &str) -> JsValue {
        let found = self.0.search(words);
        to_js(&found.into_iter().map(EntryState::from).collect::<Vec<_>>())
    }

    /// The entries for an instruction, and for how it finds what it works on.
    #[wasm_bindgen(
        js_name = forOpcode,
        unchecked_return_type = "{ instruction: Entry | null; mode: Entry | null }"
    )]
    pub fn for_opcode(&self, opcode: u8) -> JsValue {
        #[derive(Serialize)]
        struct Found<'a> {
            instruction: Option<EntryState<'a>>,
            mode: Option<EntryState<'a>>,
        }
        let opcode = Opcode::decode(opcode);
        to_js(&Found {
            instruction: self.0.instruction(opcode.mnemonic).map(EntryState::from),
            mode: self.0.mode(opcode.mode).map(EntryState::from),
        })
    }

    /// Everything about an entry in lines without marks, as `emu6502 explain` prints it. Throws an
    /// `Error` that names others if there is no such entry.
    pub fn describe(&self, name: &str) -> Result<Vec<String>, JsError> {
        let entry = self.0.find(name).map_err(error)?;
        Ok(self.0.describe(entry))
    }
}

/// What an instruction costs and changes, found by running it. Null for an opcode that locks up the
/// processor.
#[wasm_bindgen(unchecked_return_type = "Measured | null")]
pub fn measure(opcode: u8) -> JsValue {
    to_js(&emu6502_facts::measure(opcode).map(MeasuredState::from))
}

/// Every way to write an instruction, such as `LDA`. Empty if there is none of that name.
#[wasm_bindgen(unchecked_return_type = "Form[]")]
pub fn forms(name: &str) -> JsValue {
    let mut all = (0..=255).map(Opcode::decode);
    let found = all.find(|it| it.mnemonic.name().eq_ignore_ascii_case(name));
    let forms = found.map(|it| emu6502_facts::forms(it.mnemonic));
    let forms = forms.unwrap_or_default().into_iter().map(FormState::from);
    to_js(&forms.collect::<Vec<_>>())
}

/// What there is to say right now about the flag or register that an entry is about, by its id.
/// `cpu` is what a machine's `cpu` gives. Null for any other entry.
#[wasm_bindgen(js_name = describeNow, unchecked_return_type = "string | null")]
pub fn describe_now(
    id: &str,
    #[wasm_bindgen(unchecked_param_type = "CpuState")] cpu: JsValue,
) -> Result<JsValue, JsError> {
    let cpu = read_cpu(cpu).map_err(error)?;
    Ok(to_js(&now(id, &cpu)))
}

/// Cut an entry's text at its marks, to show code and titles in their own way.
#[wasm_bindgen(unchecked_return_type = "TextSpan[]")]
pub fn spans(text: &str) -> JsValue {
    #[derive(Serialize)]
    struct Span<'a> {
        kind: &'static str,
        text: &'a str,
    }
    let spans = emu6502_facts::spans(text).map(|it| Span {
        kind: match it.kind {
            Kind::Words => "words",
            Kind::Code => "code",
            Kind::Title => "title",
        },
        text: it.text,
    });
    to_js(&spans.collect::<Vec<_>>())
}

#[derive(Serialize)]
struct EntryState<'a> {
    id: &'a str,
    subject: &'a str,
    name: &'a str,
    meaning: &'a str,
    short: &'a str,
    more: &'a [String],
    bits: Vec<BitsState<'a>>,
    see: &'a [String],
    guide: &'a str,
    checks: &'a [String],
    quicker: &'a [(String, String)],
}

impl<'a> From<&'a Entry> for EntryState<'a> {
    fn from(entry: &'a Entry) -> Self {
        // Every field, so that a new one can't be left out.
        let Entry {
            id,
            subject,
            name,
            meaning,
            short,
            more,
            bits,
            see,
            guide,
            checks,
            quicker,
        } = entry;
        Self {
            id,
            subject,
            name,
            meaning,
            short,
            more,
            bits: bits.iter().map(BitsState::from).collect(),
            see,
            guide,
            checks,
            quicker,
        }
    }
}

#[derive(Serialize)]
struct BitsState<'a> {
    high: u8,
    low: u8,
    name: &'a str,
    does: &'a str,
}

impl<'a> From<&'a Bits> for BitsState<'a> {
    fn from(
        Bits {
            high,
            low,
            name,
            does,
        }: &'a Bits,
    ) -> Self {
        Self {
            high: *high,
            low: *low,
            name,
            does,
        }
    }
}

#[derive(Serialize)]
struct MeasuredState {
    bytes: usize,
    fewest: u32,
    most: u32,
    jumps: Option<u32>,
    flags: Vec<String>,
    cost: String,
    changes: String,
}

impl From<Measured> for MeasuredState {
    fn from(measured: Measured) -> Self {
        let Measured {
            bytes,
            fewest,
            most,
            jumps,
            flags,
        } = measured;
        let letters = emu6502_facts::letters(flags);
        Self {
            bytes: bytes.into(),
            fewest,
            most,
            jumps,
            flags: letters.iter().map(char::to_string).collect(),
            cost: measured.cost(),
            changes: measured.changes(),
        }
    }
}

#[derive(Serialize)]
struct FormState {
    opcode: u8,
    example: String,
    undocumented: bool,
    measured: Option<MeasuredState>,
}

impl From<Form> for FormState {
    fn from(form: Form) -> Self {
        let Form {
            opcode,
            example,
            undocumented,
            measured,
        } = form;
        Self {
            opcode,
            example,
            undocumented,
            measured: measured.map(MeasuredState::from),
        }
    }
}
