//! `screen`.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use emu6502_c64::{Machine, Stop, C64};
use emu6502_nes::Nes;

/// Run some frames, and warn on standard error about anything that keeps the
/// picture from being what a real C64 would show.
pub fn run(c64: &mut C64, frames: u64) {
    for frame in 0..frames {
        if c64.run_frame(|_| false) != Some(Stop::FrameDone) {
            eprintln!("warning: the processor jammed after {frame} frames");
            break;
        }
    }
    warn(c64.unsupported.names().collect());
}

/// The same on an NES.
pub fn run_nes(nes: &mut Nes, frames: u64) {
    let end = nes.ppu.frame + frames;
    while nes.ppu.frame < end {
        if nes.cpu.is_jammed() {
            eprintln!("warning: the processor jammed");
            break;
        }
        nes.tick();
    }
    warn(nes.unsupported.names().collect());
}

fn warn(missing: Vec<&str>) {
    if !missing.is_empty() {
        eprintln!(
            "warning: this program uses {}, which this version does not emulate",
            missing.join(" and ")
        );
    }
}

/// Print the text on the screen. Where it isn't all text, say on standard error
/// how to see the rest.
pub fn print(c64: &C64, out: &mut impl Write) -> io::Result<()> {
    if c64.vic.shows_bitmap() {
        eprintln!("note: this program shows a bitmap; --png <file> saves it as a picture");
    }
    for row in c64.text() {
        writeln!(out, "{row}")?;
    }
    Ok(())
}

pub fn save(machine: &impl Machine, file: &Path) -> Result<(), String> {
    write_png(machine, file).map_err(|error| format!("cannot write {}: {error}", file.display()))
}

fn write_png(machine: &impl Machine, file: &Path) -> Result<(), png::EncodingError> {
    let screen = machine.screen().expect("only machines with one get here");
    let out = BufWriter::new(File::create(file)?);
    let mut encoder = png::Encoder::new(out, screen.width as u32, screen.height as u32);
    let mut pixels = screen.pixels.to_vec();
    if screen.tints.is_empty() {
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(screen.palette.concat());
    } else {
        encoder.set_color(png::ColorType::Rgb);
        pixels = screen.colors().flatten().collect();
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()
}
