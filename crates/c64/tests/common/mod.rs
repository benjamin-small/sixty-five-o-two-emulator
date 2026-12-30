//! What the tests share: a C64 to try things on, starting VICE's test programs, and
//! reading and saving pictures.

// Each test program is built with its own copy, and none of them uses all of it.
#![allow(dead_code)]

pub mod stage;

use std::env;
use std::f64::consts::TAU;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use emu6502_c64::{Machine, C64, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::open_roms;

/// Where `scripts/fetch-test-suites.sh` puts one of the suites.
pub fn suite(name: &str) -> PathBuf {
    let suites = env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    );
    suites.join(name)
}

/// A C64 where someone has just typed `RUN`, which is how VICE starts a program.
/// Some of them draw over what is on the screen, so that shows in their pictures.
/// `wait` is how long the C64 has been at its prompt, in cycles.
pub fn start(program: &[u8], wait: u64) -> C64 {
    let mut c64 = C64::new(open_roms());
    c64.activity.enabled = false;
    assert!(c64.wait_for_prompt());
    c64.run_cycles(wait);

    let [0x01, 0x08, program @ ..] = program else {
        panic!("not a program that loads at $0801");
    };
    let end = 0x0801 + program.len();
    c64.ram[0x0801..end].copy_from_slice(program);
    for pointer in [0x2D, 0x2F, 0x31, 0xAE] {
        c64.ram[pointer..pointer + 2].copy_from_slice(&(end as u16).to_le_bytes());
    }
    // What has been typed and not yet read, and how much of it there is
    c64.ram[0x0277..0x027B].copy_from_slice(b"RUN\r");
    c64.ram[0xC6] = 4;
    c64
}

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

/// How strong each note in some samples is, evenly spaced from none to half of their rate.
pub fn notes(samples: &[i16]) -> Vec<f64> {
    let count = samples.len();
    let middle = samples.iter().map(|&it| it as f64).sum::<f64>() / count as f64;
    // Fade the ends out, or they would sound like notes of their own. (This is a Blackman-Harris
    // window)
    let faded = samples.iter().enumerate().map(|(at, &sample)| {
        let turn = TAU * at as f64 / count as f64;
        let fade = 0.35875 - 0.48829 * turn.cos() + 0.14128 * (2.0 * turn).cos()
            - 0.01168 * (3.0 * turn).cos();
        ((sample as f64 - middle) * fade, 0.0)
    });
    let mut wave: Vec<(f64, f64)> = faded.collect();
    split_into_notes(&mut wave);
    let size = (count * count) as f64;
    let halves = wave[..count / 2].iter();
    halves.map(|(x, y)| (x * x + y * y) / size).collect()
}

/// How loud 48,000 samples a second are, in decibels: over all, then in each octave from the one
/// around 63 waves a second up to 16,000.
pub fn octaves(samples: &[i16]) -> Vec<f64> {
    let mut octaves = vec![0.0; 10];
    for (note, power) in notes(samples).into_iter().enumerate() {
        let hertz = note as f64 * 48_000.0 / samples.len() as f64;
        let octave = (hertz / 63.0).log2().round();
        if (0.0..9.0).contains(&octave) {
            octaves[1 + octave as usize] += power;
            octaves[0] += power;
        }
    }
    let decibels = |power: f64| 10.0 * power.max(1e-6).log10();
    octaves.into_iter().map(decibels).collect()
}

/// Turn a wave into how strong each note in it is, as an across and an up. (This is a fast Fourier
/// transform. The length has to be a power of 2)
fn split_into_notes(wave: &mut [(f64, f64)]) {
    let count = wave.len();
    if count == 1 {
        return;
    }
    let mut even: Vec<_> = wave.iter().step_by(2).copied().collect();
    let mut odd: Vec<_> = wave.iter().skip(1).step_by(2).copied().collect();
    split_into_notes(&mut even);
    split_into_notes(&mut odd);
    for at in 0..count / 2 {
        let (sine, cosine) = (-TAU * at as f64 / count as f64).sin_cos();
        let (x, y) = odd[at];
        let turned = (x * cosine - y * sine, x * sine + y * cosine);
        wave[at] = (even[at].0 + turned.0, even[at].1 + turned.1);
        wave[at + count / 2] = (even[at].0 - turned.0, even[at].1 - turned.1);
    }
}
