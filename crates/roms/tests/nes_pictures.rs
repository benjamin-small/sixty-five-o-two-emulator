//! What each NES game's demo looks like after a while. By then one different
//! choice anywhere would have changed it all.
//!
//! These pictures are our own, unlike the C64's, which VICE took. After changing
//! play on purpose, `UPDATE_PICTURES=1 cargo test -p emu6502-roms --test
//! nes_pictures` takes new ones. Look at them before keeping them.

use std::fs::File;
use std::io::BufReader;

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;
use emu6502_roms::{Program, DEEP_ROOTS, NIGHT_TRAIN, STAINED_GLASS};

#[test]
fn deep_roots_looks_the_same() {
    check(DEEP_ROOTS, 1_300);
}

#[test]
fn night_train_looks_the_same() {
    check(NIGHT_TRAIN, 960);
}

#[test]
fn stained_glass_looks_the_same() {
    check(STAINED_GLASS, 300);
}

fn check(program: Program, frames: u64) {
    let mut nes = Nes::new(Cartridge::from_file(program.file).unwrap());
    while nes.ppu.frame < frames {
        nes.tick();
    }
    let colors = nes.screen().unwrap().colors().flatten().collect::<Vec<_>>();
    let path = format!("{}/tests/{}.png", env!("CARGO_MANIFEST_DIR"), program.id);
    if std::env::var_os("UPDATE_PICTURES").is_some() {
        let mut encoder = png::Encoder::new(File::create(&path).unwrap(), 256, 240);
        encoder.set_color(png::ColorType::Rgb);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&colors).unwrap();
    }
    let decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut before = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut before).unwrap();
    let pixels = before.chunks(3).zip(colors.chunks(3));
    let different = pixels.filter(|(before, now)| before != now).count();
    assert_eq!(different, 0, "pixels differ from {}.png", program.id);
}
