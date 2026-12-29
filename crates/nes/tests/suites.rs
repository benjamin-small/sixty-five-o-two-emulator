//! Test programs written for the real console. They have no license, so they are
//! downloaded by `scripts/fetch-test-suites.sh` and only run when asked for:
//!
//! ```sh
//! cargo test --release -p emu6502-nes --test suites -- --ignored
//! ```

use std::path::PathBuf;

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::Nes;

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
const BOARDS_TRIED: usize = 24;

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
