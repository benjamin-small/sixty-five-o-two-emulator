//! `screen`.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use emu6502_c64::{Machine, Stop, C64};
use emu6502_nes::Nes;
use emu6502_pc::{Pc, Picture};

/// Run some frames, and warn on standard error if the processor stops.
pub fn run(c64: &mut C64, frames: u64) {
    for frame in 0..frames {
        if c64.run_frame(|_| false) != Some(Stop::FrameDone) {
            eprintln!("warning: the processor jammed after {frame} frames");
            break;
        }
    }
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

/// Print the text on a PC's screen, or say how to see a picture.
pub fn print_pc(pc: &Pc, out: &mut impl Write) -> io::Result<()> {
    match pc.video.text() {
        Some(rows) => rows
            .iter()
            .try_for_each(|row| writeln!(out, "{}", row.trim_end())),
        None => {
            eprintln!("note: this program shows a picture; --png <file> saves it");
            Ok(())
        }
    }
}

/// Save what a PC's screen shows.
pub fn save_picture(picture: &Picture, file: &Path) -> Result<(), String> {
    let write = || -> Result<(), png::EncodingError> {
        let out = BufWriter::new(File::create(file)?);
        let mut encoder = png::Encoder::new(out, picture.width as u32, picture.height as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(picture.colors.concat());
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&picture.dots)?;
        writer.finish()
    };
    write().map_err(|error| format!("cannot write {}: {error}", file.display()))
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
