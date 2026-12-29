//! What the tests share: a C64 to try things on, and reading and saving pictures.

// Each test program is built with its own copy, and none of them uses all of it.
#![allow(dead_code)]

pub mod stage;

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use emu6502_c64::{HEIGHT, PALETTE, WIDTH};

/// A picture that VICE saved, as color numbers.
pub fn read(path: &Path) -> Vec<u8> {
    let file = File::open(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width as usize, info.height as usize), (WIDTH, HEIGHT));
    bytes[..info.buffer_size()]
        .chunks(info.color_type.samples())
        .map(|pixel| {
            let color = PALETTE.iter().position(|known| known[..] == pixel[..3]);
            color.unwrap_or_else(|| panic!("{pixel:?} is not one of our colors")) as u8
        })
        .collect()
}

/// Save a picture for a person to look at.
pub fn save(name: &str, picture: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = BufWriter::new(File::create(&path).unwrap());
    let mut encoder = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(PALETTE.concat());
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(picture).unwrap();
    path
}

/// The file name for the picture of one of VICE's test programs, such as
/// `border-border-250.png` for `border/border-250`.
pub fn file_name(program: &str) -> String {
    program.replace('/', "-") + ".png"
}

/// How our picture differs from VICE's, if it does.
pub fn difference(ours: &[u8], reference: &[u8]) -> Option<String> {
    let mut different = (0..ours.len()).filter(|&at| ours[at] != reference[at]);
    let first = different.next()?;
    Some(format!(
        "{} pixels differ, the first at x {} y {}: {} where VICE has {}",
        1 + different.count(),
        first % WIDTH,
        first / WIDTH,
        ours[first],
        reference[first],
    ))
}
