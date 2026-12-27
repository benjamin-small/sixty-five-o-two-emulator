//! Pictures drawn by our own test programs, compared with the ones the VICE
//! emulator draws for the same programs. The programs' source is in `video`;
//! `scripts/vice/make-references.sh` makes the pictures.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;

use emu6502_c64::{Machine, C64, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::open_roms;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/video")
}

/// VICE's picture as color numbers.
fn reference(name: &str) -> Vec<u8> {
    let file = File::open(folder().join(name).with_extension("png")).unwrap();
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

/// Our picture of the same program, at the moment it reports it is done.
fn ours(name: &str) -> Vec<u8> {
    let program = fs::read(folder().join(name).with_extension("prg")).unwrap();
    let mut c64 = C64::new(open_roms());
    c64.load_program(&program).unwrap();
    for _ in 0..10_000_000 {
        let cycle = c64.tick();
        if cycle.is_write && cycle.address == 0xD7FF {
            return c64.vic.picture;
        }
    }
    panic!("{name} never finished; it is at ${:04X}", c64.cpu.pc);
}

/// Save a picture for a person to look at.
fn save(name: &str, picture: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = BufWriter::new(File::create(&path).unwrap());
    let mut encoder = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(PALETTE.concat());
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(picture).unwrap();
    path
}

fn compare(name: &str) {
    let (ours, reference) = (ours(name), reference(name));
    let different: Vec<usize> = (0..ours.len())
        .filter(|&at| ours[at] != reference[at])
        .collect();
    if let Some(&first) = different.first() {
        let path = save(&format!("{name}.png"), &ours);
        panic!(
            "{} pixels differ, the first at x {} y {}: {} where VICE has {}. Ours: {}",
            different.len(),
            first % WIDTH,
            first / WIDTH,
            ours[first],
            reference[first],
            path.display()
        );
    }
}

macro_rules! pictures {
    ($($name:ident)*) => {$(
        #[test]
        fn $name() {
            compare(stringify!($name));
        }
    )*};
}

pictures! { blank extended interrupt midline modes multicolor rows scroll stripes text }
