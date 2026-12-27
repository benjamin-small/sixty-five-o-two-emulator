//! `screen`.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use emu6502_c64::{Machine, Stop, C64, HEIGHT, PALETTE, WIDTH};

/// Run some frames, and warn on standard error about anything that keeps the
/// picture from being what a real C64 would show.
pub fn run(c64: &mut C64, frames: u64) {
    for frame in 0..frames {
        if c64.run_frame(|_| false) != Some(Stop::FrameDone) {
            eprintln!("warning: the processor jammed after {frame} frames");
            break;
        }
    }
    let missing: Vec<&str> = c64.unsupported.names().collect();
    if !missing.is_empty() {
        eprintln!(
            "warning: this program uses {}, which this version does not emulate",
            missing.join(" and ")
        );
    }
}

pub fn print(c64: &C64, out: &mut impl Write) -> io::Result<()> {
    for row in c64.text() {
        writeln!(out, "{row}")?;
    }
    Ok(())
}

pub fn save(c64: &C64, file: &Path) -> Result<(), String> {
    write_png(c64, file).map_err(|error| format!("cannot write {}: {error}", file.display()))
}

fn write_png(c64: &C64, file: &Path) -> Result<(), png::EncodingError> {
    let out = BufWriter::new(File::create(file)?);
    let mut encoder = png::Encoder::new(out, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(PALETTE.concat());
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&c64.vic.picture)?;
    writer.finish()
}
