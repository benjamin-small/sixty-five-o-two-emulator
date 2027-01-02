//! Test programs written for the real console. They have no license, so they are
//! downloaded by `scripts/fetch-test-suites.sh` and only run when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-nes --test suites -- --ignored
//! ```

use std::path::PathBuf;

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::{Buttons, Nes, CYCLES_PER_SECOND};

fn suites() -> PathBuf {
    std::env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    )
}

fn start(path: &str) -> Nes {
    let path = suites().join(path);
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Nes::new(
        Cartridge::from_file(&file).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
    )
}

/// What the first screen says. These programs number their shapes as ASCII.
fn text(nes: &Nes) -> String {
    let rows = nes.ppu.screens[..0x3C0].chunks(32);
    let lines = rows.map(|row| {
        let letters = row.iter().map(|&tile| match tile {
            0x20..=0x7E => tile as char,
            _ => ' ',
        });
        letters.collect::<String>().trim().to_string()
    });
    lines
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Newer programs leave a result at $6000 and a message after it.
fn reports_in_memory(nes: &Nes) -> bool {
    [0x6001, 0x6002, 0x6003].map(|at| nes.peek(at)) == [0xDE, 0xB0, 0x61]
}

/// These depend on how the two chips happen to line up, so they only print a
/// checksum. These are the ones their author saw on real consoles.
const SEEN_ON_CONSOLES: [&str; 7] = [
    "159A7A8F", "5E3DF9C4", "85CFD627", "F018C287", "440EF923", "E52F41A5", "Passed",
];

fn run(path: &str) -> Result<(), String> {
    const RUNNING: u8 = 0x80;
    const NEEDS_RESET: u8 = 0x81;
    let mut nes = start(path);
    nes.activity.enabled = false;
    let mut reset_at = None;
    for frame in 0..60 * 60 {
        nes.run_frame(|_| false);
        if reports_in_memory(&nes) {
            match nes.peek(0x6000) {
                RUNNING => reset_at = None,
                NEEDS_RESET => match reset_at {
                    None => reset_at = Some(frame + 10),
                    Some(at) if at == frame => {
                        nes.reset();
                        reset_at = None;
                    }
                    _ => {}
                },
                0 => return Ok(()),
                code => {
                    let message = (0x6004..0x7000)
                        .map(|at| nes.peek(at))
                        .take_while(|&it| it != 0);
                    let message: String = message.map(char::from).collect();
                    return Err(format!("{path}: {code}: {}", message.trim()));
                }
            }
            continue;
        }
        if frame % 30 != 0 {
            continue;
        }
        let text = text(&nes);
        if text.contains("PASSED")
            || text.contains("$01")
            || SEEN_ON_CONSOLES.iter().any(|it| text.contains(it))
        {
            return Ok(());
        }
        if text.contains("FAILED")
            || text.contains("Failed")
            || text.contains("rror")
            || text.contains('$')
        {
            nes.run_cycles(200_000);
            return Err(format!("{path}: {}", self::text(&nes)));
        }
    }
    Err(format!("{path}: never finished: {}", text(&nes)))
}

/// How many boards Holy Mapperel is tried on.
const BOARDS_TRIED: usize = 33;

/// Programs that test something this console doesn't do, and why.
const NOT_OURS: [&str; 3] = [
    // The author's own console had other colors in it when it was switched on.
    "power_up_palette.nes",
    // One instruction, $AB, gives results that differ from chip to chip. Ours
    // matches the chip that the SingleStepTests were recorded from.
    "03-immediate.nes",
    // A later version of the chip, which counts differently from the usual one.
    "6-MMC3_alt.nes",
];

fn check(folder: &str) {
    let mut paths = Vec::new();
    find(&suites().join(folder), &mut paths);
    paths.retain(|path| !NOT_OURS.iter().any(|name| path.ends_with(name)));
    paths.sort();
    assert!(!paths.is_empty(), "nothing in {folder}");
    let failures: Vec<String> = std::thread::scope(|scope| {
        let running: Vec<_> = paths
            .iter()
            .map(|path| scope.spawn(move || run(path)))
            .collect();
        running
            .into_iter()
            .filter_map(|it| it.join().unwrap().err())
            .collect()
    });
    assert!(
        failures.is_empty(),
        "{} of {} failed\n{}",
        failures.len(),
        paths.len(),
        failures.join("\n\n")
    );
}

fn find(folder: &std::path::Path, paths: &mut Vec<String>) {
    for entry in
        std::fs::read_dir(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()))
    {
        let path = entry.unwrap().path();
        if path.is_dir() {
            find(&path, paths);
        } else if path.extension().is_some_and(|it| it == "nes") {
            paths.push(
                path.strip_prefix(suites())
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
}

macro_rules! suites {
    ($($name:ident: $folder:literal,)*) => {
        $(
            #[test]
            #[ignore = "needs scripts/fetch-test-suites.sh"]
            fn $name() {
                check(concat!("nes/", $folder));
            }
        )*
    };
}

suites! {
    instructions: "instr_test-v5/rom_singles",
    odd_instructions: "instr_misc/rom_singles",
    instruction_times: "instr_timing/rom_singles",
    branch_times: "branch_timing_tests",
    dummy_writes: "cpu_dummy_writes",
    dummy_reads: "cpu_dummy_reads",
    running_from_registers: "cpu_exec_space",
    interrupts: "cpu_interrupts_v2/rom_singles",
    processor_reset: "cpu_reset",
    video_basics: "blargg_ppu_tests_2005.09.15b",
    end_of_picture: "ppu_vbl_nmi/rom_singles",
    end_of_picture_times: "vbl_nmi_timing",
    video_bus: "ppu_open_bus",
    video_reads: "ppu_read_buffer",
    sprite_reads: "oam_read",
    sprite_stress: "oam_stress",
    sprite_touches: "sprite_hit_tests_2005.10.05",
    ninth_sprite: "sprite_overflow_tests",
    sound: "apu_test/rom_singles",
    sound_2005: "blargg_apu_2005.07.30",
    sound_reset: "apu_reset",
    recordings: "dmc_dma_during_read4",
    two_copies: "sprdma_and_dmc_dma",
    line_counter: "mmc3_test_2/rom_singles",
}

/// Holy Mapperel, Damian Yerrick's test for people who make cartridges. It finds
/// out which board it is on, tries every bank and byte of memory, and shows four
/// digits that are all zero if nothing was wrong.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn every_board_passes_the_test_for_cartridge_makers() {
    let mut paths = Vec::new();
    find(&suites().join("holy-mapperel"), &mut paths);
    assert_eq!(paths.len(), BOARDS_TRIED);
    std::thread::scope(|scope| {
        for path in &paths {
            scope.spawn(move || {
                let mut nes = start(path);
                for _ in 0..400 {
                    nes.run_frame(|_| false);
                }
                let text = text(&nes);
                assert!(text.contains(": 0000"), "{path}:\n{text}");
            });
        }
    });
}

/// Quietust's programs for the MMC5. They report with a picture, and there is no console's picture
/// to compare with. So a person has looked at each of these beside the program's source, and the
/// numbers are to notice when one changes.
///
/// `mmc5test_v2` says which banks of shapes sprites, the background and the program get. Its
/// buttons change the sprites' size, which half of the shapes each uses, the order in which it
/// chooses banks, and whether a screen is filled. `mmc5test` has a bar at ten lines that it asks for,
/// and `mmc5exram` runs from the chip's own memory.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn the_mmc5_draws_what_a_person_has_checked() {
    let none = Buttons::default();
    let begin = Buttons {
        start: true,
        ..none
    };
    let a = Buttons { a: true, ..none };
    let b = Buttons { b: true, ..none };
    let right = Buttons {
        right: true,
        ..none
    };
    let up = Buttons { up: true, ..none };
    for (program, pictures) in [
        ("mmc5test/mmc5test", vec![(none, 0x7E1A_BCE8)]),
        (
            "mmc5test_v2/mmc5test",
            vec![
                (none, 0x52A8_123D),
                (begin, 0x24EE_2CA4),
                (a, 0xE36F_1006),
                (b, 0xDA44_B394),
                (right, 0x3D16_D16D),
                (right, 0xE735_CF2A),
                (up, 0x9806_8162),
                (begin, 0xF36B_FBCC),
            ],
        ),
        (
            "exram/mmc5exram",
            vec![(none, 0xFC58_D4A2), (none, 0x7F4E_2C8A)],
        ),
    ] {
        let mut nes = start(&format!("nes/{program}.nes"));
        for (number, (buttons, expected)) in pictures.into_iter().enumerate() {
            nes.controller1.buttons = buttons;
            (0..3).for_each(|_| _ = nes.run_frame(|_| false));
            nes.controller1.buttons = none;
            (0..37).for_each(|_| _ = nes.run_frame(|_| false));
            let checksum = nes.ppu.picture.iter().fold(0xCBF2_9CE4_u32, |sum, &color| {
                (sum ^ u32::from(color)).wrapping_mul(0x0100_0193)
            });
            assert_eq!(checksum, expected, "picture {number} of {program}");
        }
    }
}

/// How far the sound swings from its middle, for each stretch of this many
/// samples.
fn loudness(samples: &[i16], each: usize) -> Vec<f64> {
    let stretches = samples.chunks_exact(each);
    let swing = |stretch: &[i16]| {
        let mean = |of: &dyn Fn(f64) -> f64| {
            stretch.iter().map(|&it| of(it as f64)).sum::<f64>() / each as f64
        };
        let middle = mean(&|it| it);
        mean(&|it| (it - middle) * (it - middle)).sqrt()
    };
    stretches.map(swing).collect()
}

fn loudest(loudness: &[f64]) -> f64 {
    loudness.iter().copied().fold(0.0, f64::max)
}

/// Run a program and give back what it plays.
fn listen(nes: &mut Nes, seconds: u64, rate: u32) -> Vec<i16> {
    nes.activity.enabled = false;
    nes.sound.enabled = true;
    nes.sound.rate = rate;
    nes.sound.limit = usize::MAX;
    nes.run_cycles(CYCLES_PER_SECOND * seconds);
    nes.sound.samples.drain(..).collect()
}

/// Shay Green's test of how voices are mixed. Each program beeps, then plays one
/// voice together with its exact opposite, made with the recorded sound. If both
/// are mixed as in the real console, that leaves silence.
///
/// There is a fourth, for noise, that has no opposite. Its author meant people
/// to listen to it.
#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn voices_cancel_out_their_opposites() {
    for program in ["square", "triangle", "dmc"] {
        let samples = listen(
            &mut start(&format!("nes/apu_mixer/{program}.nes")),
            7,
            48_000,
        );
        // Twenty to a second.
        let loudness = loudness(&samples, 2_400);
        let beep = loudest(&loudness[70..82]);
        let left = loudest(&loudness[88..124]);
        println!("{program}: {:.1}% of a beep is left", left / beep * 100.0);
        assert!(beep > 1_000.0, "{program} didn't beep");
        assert!(left / beep < 0.03, "{program}: {left:.0} of {beep:.0}");
    }
}

/// How loud each tone in Damian Yerrick's test of volumes is on a real American
/// NES, measured in the same way from the recording that comes with it. Only how
/// they compare means anything.
const ON_A_REAL_NES: [(&str, f64); 12] = [
    ("pulse, high for 1/8", 2664.0),
    ("pulse, 1/4", 3432.0),
    ("pulse, 1/2", 3845.0),
    ("pulse, 3/4", 3410.0),
    ("both pulses, 1/8", 4535.0),
    ("both pulses, 1/4", 5900.0),
    ("both pulses, 1/2", 6745.0),
    ("both pulses, 3/4", 5859.0),
    ("triangle", 5798.0),
    ("noise", 1844.0),
    ("short noise", 1863.0),
    ("recorded sound", 5992.0),
];

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn voices_are_as_loud_as_on_a_real_console() {
    let mut nes = start("nes/volume_tests/volumes.nes");
    nes.run_cycles(CYCLES_PER_SECOND);
    nes.controller1.buttons.a = true;
    // At the recording's own rate, fifty to a second. The tones have silence between them.
    let loudness = loudness(&listen(&mut nes, 18, 44_100), 882);
    let threshold = loudest(&loudness) * 0.04;
    let tones: Vec<f64> = loudness
        .split(|&it| it <= threshold)
        .filter(|tone| tone.len() >= 4)
        .map(|tone| (tone.iter().map(|it| it * it).sum::<f64>() / tone.len() as f64).sqrt())
        .collect();
    assert!(tones.len() >= ON_A_REAL_NES.len(), "{} tones", tones.len());
    // Compare each with the average of them all.
    let decibels = |loudness: f64| 20.0 * loudness.log10();
    let differences: Vec<f64> = ON_A_REAL_NES
        .iter()
        .zip(&tones)
        .map(|((_, real), ours)| decibels(*ours) - decibels(*real))
        .collect();
    let average = differences.iter().sum::<f64>() / differences.len() as f64;
    for ((name, _), difference) in ON_A_REAL_NES.iter().zip(&differences) {
        println!("{name}: {:+.1} dB", difference - average);
    }
    for ((name, _), difference) in ON_A_REAL_NES.iter().zip(differences) {
        assert!((difference - average).abs() < 2.0, "{name}");
    }
}
