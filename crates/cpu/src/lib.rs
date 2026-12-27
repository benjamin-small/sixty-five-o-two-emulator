//! A cycle-accurate NMOS 6502 whose internals are open to the app using it.
//!
//! This crate is `no_std` on purpose: it cannot open files, read a clock, or
//! start threads. Apps do those things and hand the data in.
#![no_std]

mod flags;

pub use flags::Flags;
