//! What the parts of a 6502 and the computers around it are for, in plain words.
//!
//! The words are in Markdown files in the `text` folder next to this code, an entry for each
//! thing. This crate reads them, finds the one you want, and measures what an instruction costs.
//!
//! ```
//! use emu6502_facts::{measure, Facts};
//!
//! let facts = Facts::ours();
//! let entry = facts.entry("lda").unwrap();
//! assert_eq!(entry.name, "LDA");
//! assert_eq!(entry.meaning, "load A");
//! println!("{}", entry.short);
//!
//! // Bytes, cycles and flags aren't in the text. They come from running the instruction.
//! let load = measure(0xBD).unwrap();
//! assert_eq!(load.to_string(), "3 bytes. 4 cycles, or 5 into the next page. Can change N and Z.");
//! ```
//!
//! An app that would rather not carry the text can read it from anywhere and hand it to
//! [`Facts::read`].
#![no_std]

extern crate alloc;

mod entry;
mod facts;
mod measure;
mod now;
mod text;

pub use emu6502_cpu as cpu;
pub use entry::{Bits, Entry, Place};
pub use facts::{Facts, NotFound, TEXTS};
pub use measure::{forms, letters, measure, Form, Measured};
pub use now::now;
pub use text::{plain, spans, Kind, Span, TextError};
