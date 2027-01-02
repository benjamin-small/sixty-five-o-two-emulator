//! Runs the real `emu6502` program, as a person or script would.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use emu6502_roms::{DEEP_ROOTS, TURNIP_PATROL};
use serde_json::Value;

fn emu6502(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_emu6502"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that never reads its input may already have exited.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(arguments: &[&str]) -> String {
    let output = emu6502(arguments, "");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    String::from_utf8(output.stdout).unwrap()
}

fn failure(arguments: &[&str]) -> String {
    let output = emu6502(arguments, "");
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

fn debug(file: &str, commands: &str) -> String {
    let output = emu6502(&["debug", file], commands);
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn fibonacci() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/fibonacci.prg");
    path.to_str().unwrap().into()
}

/// Write a raw program to a file of its own. Tests run at the same time, so
/// two that want the same name get a file each.
fn program(name: &str, bytes: &[u8]) -> String {
    static WRITTEN: AtomicUsize = AtomicUsize::new(0);
    let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{number}-{name}"));
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().into()
}

fn stop_reason(arguments: &[&str]) -> Value {
    let result: Value = serde_json::from_str(&text(arguments)).unwrap();
    result["stop"].clone()
}

#[test]
fn run_says_why_it_stopped_and_shows_the_registers() {
    let output = text(&["run", &fibonacci()]);
    assert!(output.contains("Stopped at $061B"), "{output}");
    assert!(output.contains("reached BRK"), "{output}");
    assert!(output.contains("A=E9 X=0C"), "{output}");
}

#[test]
fn explain_says_what_an_instruction_does_and_costs() {
    let output = text(&["explain", "LDA"]);
    assert!(
        output.starts_with("LDA: load A\n\nCopies a byte into A"),
        "{output}"
    );
    assert!(output.contains("\n LDA $1234,X  3 bytes. 4 cycles, or 5 into the next page.\n"));
    assert!(output.contains("\nCan change N and Z.\n"), "{output}");
    assert!(output.lines().all(|line| line.len() <= 80), "{output}");
    // Names of two words need no quotes.
    assert!(text(&["explain", "the", "stack"]).starts_with("The stack\n"));
}

#[test]
fn explain_can_answer_in_json() {
    let result: Value = serde_json::from_str(&text(&["explain", "beq", "--json"])).unwrap();
    assert_eq!(result["name"], "BEQ");
    assert_eq!(result["meaning"], "branch if equal");
    assert_eq!(result["see"][0], "flag/z");
    let form = &result["forms"][0];
    assert_eq!(form["opcode"], 0xF0);
    assert_eq!(form["measured"]["cycles"]["if_it_jumps"], 3);
    let bits: Value = serde_json::from_str(&text(&["explain", "d011", "--json"])).unwrap();
    assert_eq!(bits["bits"][0]["high"], 7);
    assert_eq!(bits["forms"], serde_json::json!([]));
}

#[test]
fn explain_says_what_is_at_an_address_on_each_computer() {
    // On a C64, unless it says otherwise.
    assert!(text(&["explain", "$0400"]).starts_with("Screen memory\n"));
    assert!(text(&["explain", "d051"]).starts_with("Screen control\n"));
    assert!(text(&["explain", "$a"]).starts_with("The zero page\n"));
    let on = |machine, address| text(&["explain", address, "--machine", machine]);
    assert!(on("nes", "2ff2").starts_with("What the video chip noticed\n"));
    assert!(on("nes", "8000").starts_with("The cartridge's program\n"));
    assert!(on("flat", "fffc").starts_with("The last six bytes\n"));
    let result: Value = serde_json::from_str(&text(&["explain", "d051", "--json"])).unwrap();
    let place = &result["at"][0];
    assert_eq!(place["computer"], "c64");
    assert_eq!(place["area"], "Video chip");
    assert_eq!(place["first"], 0xD011);
    assert_eq!(place["by"], 0x40);
    // Too large for an address, so it is a name.
    assert!(failure(&["explain", "$10000"]).contains("Nothing is called"));
}

/// A cartridge with an MMC3 that asks for a bank of shapes.
fn mmc3() -> String {
    let mut file = b"NES\x1a\x02\x01\x40\x00\0\0\0\0\0\0\0\0".to_vec();
    let mut rom = vec![0xEA; 32 * 1024];
    let code = [0xA9, 0x82, 0x8D, 0x00, 0x80, 0xA9, 0x05, 0x8D, 0x01, 0x80];
    rom[0x6000..0x600A].copy_from_slice(&code);
    rom[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xE0]);
    file.extend(rom);
    file.extend([0; 8 * 1024]);
    program("mmc3.nes", &file)
}

#[test]
fn debug_says_what_each_register_of_an_entry_holds() {
    // An MMC2 with LDA #3, STA $B000, LDA #5 and STA $C000
    let mut file = b"NES\x1a\x08\x10\x90\x00\0\0\0\0\0\0\0\0".to_vec();
    let mut rom = vec![0xEA; 128 * 1024];
    let code = [0xA9, 3, 0x8D, 0x00, 0xB0, 0xA9, 5, 0x8D, 0x00, 0xC0];
    rom[0x1E000..0x1E00A].copy_from_slice(&code);
    rom[0x1FFFC..0x1FFFE].copy_from_slice(&[0x00, 0xE0]);
    file.extend(rom);
    file.extend([0; 128 * 1024]);
    let output = debug(&program("mmc2.nes", &file), "step 4\nexplain mmc2/shapes\n");
    let holds = "\nRight now: B000 holds 03.\nC000 holds 05.\nD000 holds 00.\nE000 holds 00.\n";
    assert!(output.contains(holds), "{output}");
}

#[test]
fn debug_says_what_is_at_an_address_and_what_it_holds() {
    let commands = "step 4\nexplain 9ffe\nexplain mmc3/select\nexplain mmc3/start-over\n";
    let output = debug(&mmc3(), commands);
    let answer = |name: &str| {
        let mut answers = output.split("\n> ");
        let found = answers.find(|it| it.starts_with(name));
        found.unwrap_or_else(|| panic!("{output}"))
    };
    let address = answer("The cartridge's program");
    let register = answer("MMC3: what comes next");
    let order = answer("MMC3: start counting again");
    // Reading gives the program, and a store goes elsewhere.
    let words = address.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in [
        "Right now: reading 9FFE gives EA, which is 234 in decimal.",
        "A store there is for the MMC3: explain mmc3/select.",
    ] {
        assert!(words.contains(expected), "{address}");
    }
    let holds = "\nRight now: it holds 82, which is 130 in decimal.\nBit 7, Shapes: 1\n";
    assert!(register.contains(holds), "{register}");
    assert!(register.contains("\nBits 0-2, Which: 2"), "{register}");
    // What was stored there makes no difference, so nothing keeps it.
    assert!(!order.contains("Right now"), "{order}");
}

/// A cartridge with an MMC5 that gives sprites and the background their own shapes, puts memory at 8000, multiplies
/// 12 by 30, and asks to be interrupted at line 100.
fn mmc5() -> String {
    let mut file = b"NES\x1a\x02\x02\x50\x00\0\0\0\0\0\0\0\0".to_vec();
    let mut rom = vec![0xEA; 32 * 1024];
    let orders = [
        (0x2000u16, 0x20),
        (0x5123, 3),
        (0x5128, 9),
        (0x5114, 1),
        (0x5205, 12),
        (0x5206, 30),
        (0x5203, 100),
        // A note on the first of its own pulses, and its recording in the middle.
        (0x5015, 3),
        (0x5000, 0xBF),
        (0x5002, 253),
        (0x5003, 0),
        (0x5011, 0x80),
    ];
    let store = |(address, value): (u16, u8)| {
        let [low, high] = address.to_le_bytes();
        [0xA9, value, 0x8D, low, high]
    };
    let code: Vec<u8> = orders.into_iter().flat_map(store).collect();
    rom[0x6000..0x6000 + code.len()].copy_from_slice(&code);
    rom[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xE0]);
    file.extend(rom);
    file.extend([0; 16 * 1024]);
    program("mmc5.nes", &file)
}

#[test]
fn an_mmc5_is_described() {
    let output = text(&["cartridge", &mmc5()]);
    for expected in [
        "MMC5 board (mapper 5)",
        "64 KB of program RAM, in 8 banks of 8 KB",
        "1 KB of memory inside its chip",
        "The video chip sees:\n  0000-03FF  picture ROM, bank 0 of 0-15",
    ] {
        assert!(output.contains(expected), "{expected}\n{output}");
    }
    let facts: Value = serde_json::from_str(&text(&["cartridge", &mmc5(), "--json"])).unwrap();
    assert_eq!(facts["picture_windows"], facts["background_windows"]);

    let output = debug(
        &mmc5(),
        "step 14\nbanks\nexplain 5205\nexplain mmc5/multiply\nexplain 5203\nexplain 5c00\n",
    );
    for expected in [
        "8000-9FFF  program RAM, bank 1 of 0-7",
        "Sprites see:\n  0000-03FF  picture ROM, bank 0 of 0-15",
        "  0C00-0FFF  picture ROM, bank 3 of 0-15",
        "The background sees:\n  0000-03FF  picture ROM, bank 9 of 0-15",
        // What reading gives isn't what was stored.
        "Right now: reading 5205 gives 68, which is 104 in decimal.",
        "It was set to 0C, which is 12 in decimal.",
        "Right now: 5205 holds 68, which is 104 in decimal, and was set to 0C",
        "Right now: 5203 was set to 64, which is 100 in decimal.",
        "The chip's own memory",
    ] {
        assert!(output.contains(expected), "{expected}\n{output}");
    }
    assert!(!output.contains("A store there is for"), "{output}");

    let output = debug(&mmc5(), "step 24\nvoices\n");
    for expected in [
        "Pulse 1      silent: it is switched off\n",
        "Recording    silent\n",
        "Pulse 3      A4     440 Hz  volume 15\n",
        "Pulse 4      silent: it has no note to play\n",
        "Recording 2  at 128 of 255\n",
        // By the last `STA $5011`.
        "  5011 = 80, by ",
    ] {
        assert!(output.contains(expected), "{expected}\n{output}");
    }
}

#[test]
fn explain_names_what_is_close() {
    let problem = failure(&["explain", "carry"]);
    assert!(
        problem.starts_with("error: Nothing is called \"carry\". Try flag/c, "),
        "{problem}"
    );
}

#[test]
fn run_can_answer_in_json() {
    let result: Value = serde_json::from_str(&text(&["run", &fibonacci(), "--json"])).unwrap();
    assert_eq!(result["stop"], "brk");
    assert_eq!(result["registers"]["a"], 0xE9);
    assert_eq!(result["registers"]["pc"], 0x061B);
    assert_eq!(result["registers"]["flags"]["zero"], true);
    assert!(result["cycles"].as_u64().unwrap() > 200);
}

#[test]
fn run_stops_for_every_reason_it_promises() {
    let forever = program("forever.bin", &[0x4C, 0x00, 0x06]);
    let jam = program("jam.bin", &[0x02]);
    let two_step = program("two-step.bin", &[0xEA, 0x4C, 0x00, 0x06]);
    assert_eq!(stop_reason(&["run", &forever, "--json"]), "endless_loop");
    assert_eq!(stop_reason(&["run", &jam, "--json"]), "jammed");
    assert_eq!(
        stop_reason(&["run", &two_step, "--json", "--max-cycles", "100"]),
        "cycle_limit"
    );
    assert_eq!(
        stop_reason(&["run", &fibonacci(), "--json", "--until", "$060C"]),
        "address"
    );
}

#[test]
fn trace_prints_each_instruction_with_the_registers_before_it() {
    let output = text(&["trace", &fibonacci()]);
    let lines: Vec<&str> = output.lines().collect();
    assert!(lines[0].starts_with("0600  A9 00"), "{}", lines[0]);
    assert!(lines[0].contains("LDA #$00"), "{}", lines[0]);
    assert!(lines[3].contains("A=01"), "{}", lines[3]);
}

#[test]
fn trace_can_print_each_clock_cycle() {
    let output = text(&["trace", &fibonacci(), "--cycles", "--until", "0605"]);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[5], "       5  0200 = 00  write  write to memory");

    let json = text(&[
        "trace",
        &fibonacci(),
        "--cycles",
        "--until",
        "0605",
        "--json",
    ]);
    let last: Value = serde_json::from_str(json.lines().last().unwrap()).unwrap();
    assert_eq!(last["address"], 0x0200);
    assert_eq!(last["write"], true);
}

#[test]
fn disasm_lists_the_example_as_its_source_says() {
    let source = include_str!("../../../examples/fibonacci.s");
    let expected: Vec<String> = source
        .lines()
        .filter_map(|line| {
            let code = line.split(';').next().unwrap().trim();
            let code = code.strip_prefix("loop:").unwrap_or(code).trim();
            (!code.is_empty() && !code.starts_with('*')).then(|| code.replace("loop", "$060C"))
        })
        .collect();
    let listing = text(&["disasm", &fibonacci(), "--json"]);
    let actual: Vec<String> = listing
        .lines()
        .map(|line| {
            let line: Value = serde_json::from_str(line).unwrap();
            line["text"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn raw_files_load_where_you_say() {
    let raw = program("raw.bin", &[0xA2, 0x00, 0xE8]);
    assert_eq!(
        text(&["disasm", &raw]),
        "0600  A2 00     LDX #$00\n0602  E8        INX\n"
    );
    assert!(text(&["disasm", &raw, "--load", "0xC000"]).starts_with("C000  A2 00"));
}

#[test]
fn problems_are_explained() {
    assert!(failure(&["run", "no-such-file.prg"]).contains("cannot read no-such-file.prg"));
    let big = program("big.bin", &[0; 32]);
    assert!(failure(&["run", &big, "--load", "FFF0"]).contains("past the end of memory"));
    let short = program("short.prg", &[0]);
    assert!(failure(&["run", &short]).contains("too short"));
    assert!(failure(&["run", &big, "--load", "pizza"]).contains("not a hexadecimal address"));
}

#[test]
fn debug_can_change_a_register_and_see_the_effect() {
    let output = debug(
        &program("store.bin", &[0xA9, 0x05, 0x85, 0x10]),
        "step\nset a 42\nstep\nmem 10 1\nquit\n",
    );
    assert!(output.contains("0010  42"), "{output}");
}

#[test]
fn debug_runs_to_breakpoints() {
    let output = debug(&fibonacci(), "break 0616\ncontinue\ncontinue\nregs\n");
    assert!(output.contains("Breakpoint."), "{output}");
    assert!(output.contains("A=02 X=01"), "{output}");
}

/// JSR $0604, BRK. At $0604, INC $10, then JSR $060A, then RTS. At $060A, RTS.
fn calling() -> String {
    program(
        "calling.bin",
        &[
            0x20, 0x04, 0x06, 0x00, 0xE6, 0x10, 0x20, 0x0A, 0x06, 0x60, 0x60,
        ],
    )
}

#[test]
fn debug_stops_only_when_a_condition_holds() {
    let output = debug(&fibonacci(), "break 0610 if x = 3\nbreak\ncontinue\nquit\n");
    assert!(output.contains("Will stop at $0610 if x = 03."), "{output}");
    assert!(output.contains("ADC $0201,X  if x = 03"), "{output}");
    assert!(output.contains("Breakpoint.\nA=02 X=03"), "{output}");
}

#[test]
fn debug_stops_when_a_byte_is_read_written_or_changed() {
    let output = debug(
        &calling(),
        "break 10 read\ncontinue\njump 0600\ndelete 10\nwatch 000f-0011 if 10 = 2\ncontinue\n",
    );
    let read = "Breakpoint: $0010 was read as 00 by\n0604  E6 10     INC $10\n";
    assert!(output.contains(read), "{output}");
    assert!(output.contains("Will stop when $000F-$0011 changes if $0010 = 02."));
    let changed = "Breakpoint: $0010 changed from 01 to 02 by\n0604  E6 10     INC $10\n";
    assert!(output.contains(changed), "{output}");
}

#[test]
fn debug_steps_over_and_out() {
    let output = debug(&calling(), "over\nmem 10 1\njump 0600\nstep\nout\nout\n");
    assert!(
        output.contains("\n0603  00        BRK\n> 0010  01"),
        "{output}"
    );
    assert!(output.contains("Nothing called this"), "{output}");
    assert_eq!(output.matches("\n0603  00 ").count(), 2, "{output}");
}

#[test]
fn debug_lists_the_calls_that_led_here() {
    let output = debug(&calling(), "calls\nuntil 060a\ncalls\n");
    assert!(output.contains("> Nothing called this.\n"), "{output}");
    let calls = "> 0606  20 0A 06  JSR $060A\n0600  20 04 06  JSR $0604\n";
    assert!(output.contains(calls), "{output}");
}

#[test]
fn debug_can_turn_a_breakpoint_off_and_on() {
    let output = debug(
        &calling(),
        "break 0609\noff 0609\nbreak\nuntil 0603\njump 0600\non 0609\nstep 9\n",
    );
    assert!(output.contains("RTS  (off)"), "{output}");
    assert!(output.contains("\n0603  00 "), "{output}");
    assert!(
        output.contains("Breakpoint.\nA=00 X=00 Y=00 SP=FD"),
        "{output}"
    );
}

#[test]
fn debug_explains_mistakes_with_breakpoints() {
    let output = debug(
        &calling(),
        "break 0600 if q\nbreak 0600 if q = 1\nbreak 0600 maybe\nbreak 0700-0600\noff 0600\nwatch\nbreak\n",
    );
    for expected in [
        "> A condition is a comparison, such as x = 5.\n",
        "> 'q' is not a register, a flag or an address.\n",
        "> 'maybe' should be read, written, changed or if.",
        "> 0700-0600 ends before it starts.\n",
        "> There is no breakpoint at $0600.\n",
        "> That is not how watch works.",
        "> No breakpoints.\n",
    ] {
        assert!(
            output.contains(expected),
            "missing {expected:?} in {output}"
        );
    }
}

#[test]
fn debug_can_step_one_cycle_and_rewrite_code() {
    let output = debug(&fibonacci(), "tick\npoke 0601 7\ntick\ndis 0600 1\n");
    assert!(output.contains("read value"), "{output}");
    assert!(output.contains("A=07"), "{output}");
    assert!(output.contains("LDA #$07"), "{output}");
}

#[test]
fn debug_explains_mistakes_and_carries_on() {
    let output = debug(
        &fibonacci(),
        "dance\nset q 1\nset z 7\nmem\nstep many\ndelete 1234\nstack\nset x 9\n",
    );
    for expected in [
        "Unknown command 'dance'",
        "no register or flag called 'q'",
        "z can only be 0 or 1",
        "not how mem works",
        "'many' is not a count",
        "no breakpoint at $1234",
        "The stack is empty.",
        "X=09",
    ] {
        assert!(
            output.contains(expected),
            "missing {expected:?} in {output}"
        );
    }
}

#[test]
fn returning_to_the_same_address_is_not_an_endless_loop() {
    // JSR $0604, BRK. At $0604, JSR $0607. At $0607, RTS: the first one returns
    // to $0607 itself, the second to $0603.
    let nested = program(
        "nested-return.bin",
        &[0x20, 0x04, 0x06, 0x00, 0x20, 0x07, 0x06, 0x60],
    );
    let result: Value = serde_json::from_str(&text(&["run", &nested, "--json"])).unwrap();
    assert_eq!(result["stop"], "brk");
    assert_eq!(result["registers"]["pc"], 0x0603);

    let output = debug(&nested, "break 0603\ncontinue\n");
    assert!(output.contains("Breakpoint."), "{output}");
}

#[test]
fn a_branch_to_itself_is_an_endless_loop() {
    let branch = program("branch-forever.bin", &[0xD0, 0xFE]); // BNE to itself
    assert_eq!(stop_reason(&["run", &branch, "--json"]), "endless_loop");
    let output = debug(&branch, "continue\n");
    assert!(output.contains("jumps to itself"), "{output}");
}

#[test]
fn the_cycle_limit_holds_in_the_middle_of_an_instruction() {
    let store = program("limit.bin", &[0x85, 0x10, 0x00]); // STA $10 takes 3 cycles
    let result: Value =
        serde_json::from_str(&text(&["run", &store, "--json", "--max-cycles", "2"])).unwrap();
    assert_eq!(result["stop"], "cycle_limit");
    assert_eq!(result["cycles"], 2);

    let trace = text(&["trace", &store, "--max-cycles", "2"]);
    assert_eq!(trace.lines().count(), 1);
}

#[test]
fn disasm_shows_a_cut_off_instruction_as_plain_bytes() {
    let cut = program("cut.bin", &[0xE8, 0xAD, 0x34]); // INX, then LDA missing a byte
    assert_eq!(
        text(&["disasm", &cut]),
        "0600  E8        INX\n0601  AD 34     .byte $AD, $34\n"
    );
    let json = text(&["disasm", &cut, "--json"]);
    let last: Value = serde_json::from_str(json.lines().last().unwrap()).unwrap();
    assert_eq!(last["bytes"], serde_json::json!([0xAD, 0x34]));
    assert_eq!(last["text"], ".byte $AD, $34");
}

/// LDA #$02, STA $D020, STA $0400, then JMP to itself, behind `10 SYS 2064`.
fn c64_program(name: &str, extra: &[u8]) -> String {
    let mut bytes = vec![0x01, 0x08, 0x0B, 0x08, 10, 0, 0x9E];
    bytes.extend(b" 2064\0\0\0");
    bytes.resize(2 + 0x0F, 0);
    bytes.extend([0xA9, 2, 0x8D, 0x20, 0xD0, 0x8D, 0x00, 0x04]);
    bytes.extend(extra);
    let end = 0x0801 + bytes.len() as u16 - 2;
    bytes.extend([0x4C, end as u8, (end >> 8) as u8]);
    program(name, &bytes)
}

#[test]
fn debug_loads_a_c64_program_and_stops_at_its_first_instruction() {
    let file = c64_program("debug-c64.prg", &[]);
    let output = emu6502(
        &["debug", &file, "--machine", "c64"],
        "step 2\nmem d020 1\nregs\n",
    );
    let output = String::from_utf8(output.stdout).unwrap();
    let first = output.lines().nth(2).unwrap();
    assert_eq!(first, "0810  A9 02     LDA #$02");
    assert!(output.contains("D020  F2"), "{output}");
}

#[test]
fn a_c64_program_waiting_in_a_loop_is_not_finished() {
    // An interrupt may still take it out of the loop.
    let file = c64_program("run-c64.prg", &[]);
    let arguments = ["run", &file, "--machine", "c64", "--json"];
    let limit = ["--max-cycles", "5000"];
    let result: Value = serde_json::from_str(&text(&[&arguments[..], &limit].concat())).unwrap();
    assert_eq!(result["stop"], "cycle_limit");
    assert_eq!(result["cycles"], 5000, "not counting the C64 starting up");
    assert_eq!(result["registers"]["a"], 2);
}

#[test]
fn trace_runs_c64_programs() {
    let file = c64_program("trace-c64.prg", &[]);
    let until = ["--machine", "c64", "--until", "0818"];
    let output = text(&[&["trace", &file][..], &until].concat());
    assert_eq!(output.lines().count(), 3, "{output}");
}

#[test]
fn c64_programs_can_be_raw_bytes_with_an_address() {
    let file = program("raw-c64.bin", &[0xA2, 7, 0x00]);
    let on_c64 = ["run", &file, "--machine", "c64"];
    let output = text(&[&on_c64[..], &["--load", "c000"]].concat());
    assert!(
        output.contains("$C002") && output.contains("X=07"),
        "{output}"
    );
    assert!(failure(&on_c64).contains("--load"));
}

#[test]
fn screen_prints_25_rows_of_40_characters() {
    let output = text(&["screen", &c64_program("text.prg", &[])]);
    let rows: Vec<&str> = output.lines().collect();
    assert_eq!(rows.len(), 25);
    assert!(rows.iter().all(|row| row.chars().count() == 40));
    assert!(rows[0].starts_with('B'), "{output}");
    assert!(output.contains("READY."));
}

/// The red, green and blue of every pixel in a PNG file.
fn pixels(file: &str) -> Vec<u8> {
    let bytes = std::fs::read(file).unwrap();
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    pixels
}

#[test]
fn screen_saves_a_png() {
    let picture = program("screen.png", &[]);
    let file = c64_program("picture.prg", &[]);
    text(&["screen", &file, "--frames", "3", "--png", &picture]);
    let pixels = pixels(&picture);
    assert_eq!(pixels.len(), 384 * 272 * 3);
    assert_eq!(pixels[..3], [0x68, 0x37, 0x2B], "a red border");
}

#[test]
fn screen_has_nothing_to_warn_about() {
    // STA $D015 turns on sprites, and STA $D404 starts a note.
    let file = c64_program(
        "notes.prg",
        &[0xA9, 0x11, 0x8D, 0x15, 0xD0, 0x8D, 0x04, 0xD4],
    );
    let output = emu6502(&["screen", &file], "");
    assert!(output.status.success());
    assert_eq!(output.stderr, b"");
}

#[test]
fn screen_says_how_to_see_a_bitmap() {
    // LDA #$3B, STA $D011
    let file = c64_program("bitmap.prg", &[0xA9, 0x3B, 0x8D, 0x11, 0xD0]);
    let output = emu6502(&["screen", &file], "");
    assert!(output.status.success());
    let blank = format!("{}\n", " ".repeat(40)).repeat(25);
    assert_eq!(String::from_utf8(output.stdout).unwrap(), blank);
    let note = String::from_utf8(output.stderr).unwrap();
    assert!(
        note.contains("bitmap") && note.contains("--png") && !note.contains("warning"),
        "{note}"
    );

    let picture = program("bitmap.png", &[]);
    let saving = emu6502(&["screen", &file, "--png", &picture], "");
    assert_eq!(saving.stderr, b"", "no need to say it then");
}

#[test]
fn a_rom_of_the_wrong_size_is_explained() {
    let rom = program("short.rom", &[0; 100]);
    let file = c64_program("rom.prg", &[]);
    let message = failure(&["screen", &file, "--kernal", &rom]);
    for part in ["short.rom", "100", "8192"] {
        assert!(message.contains(part), "{message}");
    }
}

#[test]
fn users_can_supply_their_own_roms() {
    let mut characters = emu6502_roms::CHARACTERS.to_vec();
    characters[2 * 8..][..8].fill(0xFF); // B becomes a solid block
    let rom = program("characters.rom", &characters);
    let picture = program("characters.png", &[]);
    let file = c64_program("own-rom.prg", &[]);

    // The program puts a B in the top left corner of the text.
    let corner_is_solid = |options: &[&str]| {
        text(&[&["screen", &file, "--png", &picture], options].concat());
        let corner = (35 * 384 + 32) * 3;
        let pixels = pixels(&picture);
        let row = &pixels[corner..][..8 * 3];
        row.chunks(3).all(|pixel| pixel == &row[..3])
    };
    assert!(corner_is_solid(&["--characters", &rom]));
    assert!(!corner_is_solid(&[]));
    assert!(failure(&["run", &file, "--characters", &rom]).contains("--machine c64"));
}

#[test]
fn trace_leaves_out_instructions_an_interrupt_put_off() {
    // Long enough for the KERNAL's timer to interrupt, with each NOP run once
    let mut code = vec![0xEA; 10_000];
    code.push(0x00);
    let file = program("interrupted.bin", &code);
    let output = text(&["trace", &file, "--machine", "c64", "--load", "4000"]);
    let (ours, handler): (Vec<&str>, Vec<&str>) = output
        .lines()
        .partition(|line| ("4000".."6711").contains(&&line[..4]));
    assert!(!handler.is_empty(), "it was interrupted");
    let mut once = ours.clone();
    once.dedup_by_key(|line| line[..4].to_string());
    assert_eq!(ours.len(), once.len());
    assert!(ours.len() >= 10_000);
}

#[test]
fn debug_goes_back() {
    let output = debug(
        &fibonacci(),
        "break 0616\ncontinue\nback 3\nset x 5\nstep\nback\nback\nback 1000\nback\n",
    );
    let replies: Vec<&str> = output.split("\n> ").skip(3).collect();
    assert!(replies[0].contains("060D  BD 00 02"), "{output}");
    assert!(replies[2].contains("X=05"), "{output}");
    // The change is part of what happened, so it goes too.
    assert!(
        replies[3].contains("X=05") && replies[3].contains("060D"),
        "{output}"
    );
    assert!(
        replies[4].contains("X=00") && replies[4].contains("060C"),
        "{output}"
    );
    assert!(
        replies[5].starts_with("Went back 5, which is as far as it goes."),
        "{output}"
    );
    assert!(replies[5].contains("0600  A9 00"), "{output}");
    assert!(
        replies[6].starts_with("There is nothing further back."),
        "{output}"
    );
}

#[test]
fn debug_can_keep_nothing_to_go_back_to() {
    let output = emu6502(
        &["debug", &fibonacci(), "--copies", "0"],
        "step\nback\nregs\n",
    );
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.contains("With --copies 0, nothing is kept"),
        "{output}"
    );
    assert!(output.contains("0602  8D 00 02"), "{output}");
}

/// A bundled program, where it is in this project.
fn bundled(id: &str, ending: &str) -> String {
    let roms = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms");
    format!("{roms}/{id}/{id}.{ending}")
}

#[test]
fn debug_lists_what_uses_an_address() {
    let output = debug(
        &calling(),
        "uses 10\nuses 0600-060a\nuses 0300\nuses\nuses 10-0f\n",
    );
    for expected in [
        "> changes   0604  E6 10     INC $10\n",
        "> calls     0600  20 04 06  JSR $0604\ncalls     0606  20 0A 06  JSR $060A\n",
        "> Nothing found names $0300. To catch a use through a pointer: break 0300 read\n",
        "> That is not how uses works.",
        "> 10-0f ends before it starts.",
    ] {
        assert!(
            output.contains(expected),
            "missing {expected:?} in {output}"
        );
    }
}

#[test]
fn debug_divides_a_routine_into_blocks() {
    // 0600: LDX #03; DEX; BNE 0602; BEQ 060B; JSR 060B; RTS; 060B: RTS
    let program = program(
        "blocks",
        &[
            0xA2, 0x03, 0xCA, 0xD0, 0xFD, 0xF0, 0x04, 0x20, 0x0B, 0x06, 0x60, 0x60,
        ],
    );
    let output = debug(&program, "blocks\nblocks 060b\nblocks xyz\n");
    for expected in [
        "> 0600  A2 03     LDX #$03\n        then 0602\n\n0602  CA        DEX\n",
        "BNE $0602\n        0602 if it jumps, or else 0605\n",
        "BEQ $060B\n        060B if it jumps, which is another routine, or else 0607\n",
        "RTS\n> 060B  60        RTS\n",
    ] {
        assert!(
            output.contains(expected),
            "missing {expected:?} in {output}"
        );
    }
}

/// What the debug prompt says about one of the bundled NES games.
fn debug_nes(game: &str, commands: &str) -> String {
    debug(&bundled(game, "nes"), commands)
}

#[test]
fn debug_says_when_a_branch_goes_the_only_way_that_is_code() {
    // The branch at the end of fill_room is always taken, as a table comes after it.
    let address = DEEP_ROOTS.address_of("fill_room").unwrap();
    let output = debug_nes("deep-roots", &format!("blocks {address:x}\n"));
    let last = output.lines().rfind(|line| line.contains("then "));
    assert!(last.unwrap().ends_with(" if it jumps"), "{output}");
}

#[test]
fn debug_takes_a_bank_with_blocks_as_it_does_elsewhere() {
    let output = debug_nes("night-train", "blocks\nblocks 99:8000\nblocks 8000-8010\n");
    for expected in [
        "99:$8000 isn't in view. banks shows what is.",
        "blocks is about one address.",
    ] {
        assert!(output.contains(expected), "{output}");
    }
    // The first instruction of the routine, with its bank, such as 3:E000.
    let first = output.split_once("> ").unwrap().1.lines().next().unwrap();
    let place = first.split_whitespace().next().unwrap();
    assert!(place.contains(':'), "{output}");
    let again = debug_nes("night-train", &format!("blocks {place}\n"));
    assert!(again.contains(&format!("> {first}")), "{again}");
}

/// Its routines are known by name, so code that hasn't run yet is found too.
#[test]
fn debug_finds_uses_all_through_a_bundled_program() {
    let game = bundled("turnip-patrol", "prg");
    let address = TURNIP_PATROL.address_of("take_turnip").unwrap();
    let output = emu6502(
        &["debug", &game, "--machine", "c64"],
        &format!("uses {address:x}\n"),
    );
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(output.contains("> calls     "), "{output}");
}

#[test]
fn debug_shows_the_source_of_a_bundled_program() {
    let game = bundled("turnip-patrol", "prg");
    let address = TURNIP_PATROL.address_of("take_turnip").unwrap();
    let commands =
        format!("source {address:x}\npoke {address:x} ea\nsource {address:x} 1\nsource e000\n");
    let output = emu6502(&["debug", &game, "--machine", "c64"], &commands);
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.contains("> roms/turnip-patrol/patch.s\n"),
        "{output}"
    );
    let mut lines = output.lines();
    let marked = lines.find(|line| line.starts_with('>') && line.ends_with("lda #0"));
    assert!(marked.is_some(), "{output}");
    let changed =
        format!("Memory has changed since. This line made A9 at ${address:04X}, and now it is EA.");
    assert!(output.contains(&changed), "{output}");
    assert!(
        output.contains("> None of its source is at $E000."),
        "{output}"
    );
}

#[test]
fn debug_finds_source_in_the_bank_that_is_showing() {
    let output = emu6502(
        &["debug", &bundled("deep-roots", "nes")],
        "source\nsource 10\n",
    );
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(output.contains("> roms/deep-roots/"), "{output}");
    assert!(
        output.contains("None of its source is at $0010."),
        "{output}"
    );
}

#[test]
fn debug_has_no_source_for_other_programs() {
    let output = debug(&fibonacci(), "source\n");
    assert!(
        output.contains("> There is only source for the programs that come with this project."),
        "{output}"
    );
}

/// The web page's console has the same commands, and its tests read the same
/// sessions, so that what people learn in one works in the other.
#[test]
fn debug_answers_as_in_the_session_shared_with_the_web_page() {
    let arguments = ["debug", &fibonacci(), "--machine", "c64"];
    answers_as_in(include_str!("debug-session.txt"), &arguments);
}

#[test]
fn debug_answers_about_sound_as_in_the_session_shared_with_the_web_page() {
    let note = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/note.nes");
    answers_as_in(include_str!("debug-session-nes.txt"), &["debug", note]);
}

#[test]
fn debug_answers_about_a_c64s_sound_as_in_the_session_shared_with_the_web_page() {
    let note = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/note-c64.prg");
    let arguments = ["debug", note, "--machine", "c64"];
    answers_as_in(include_str!("debug-session-c64-sound.txt"), &arguments);
}

#[test]
fn frame_finishes_pictures() {
    let note = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/note-c64.prg");
    let output = emu6502(
        &["debug", note, "--machine", "c64"],
        "frame\nline\nframe 2\nline\nbreak c04c\nframe 9\n",
    );
    let output = String::from_utf8(output.stdout).unwrap();
    // The video chip has done the last cycle of the last line.
    let ends = output.matches("Line 311, cycle 63 of 63.").count();
    assert_eq!(ends, 2, "{output}");
    assert!(output.contains("Breakpoint."), "{output}");

    let output = debug(&program("frameless.bin", &[0xEA]), "frame\n");
    assert!(output.contains("This machine has no picture."), "{output}");
}

#[test]
fn voices_are_only_for_machines_with_sound() {
    let output = debug(&program("raw.bin", &[0xEA]), "voices\n");
    assert!(
        output.contains("This machine has no sound chip."),
        "{output}"
    );
}

/// Type a session's commands, and compare every answer.
#[track_caller]
fn answers_as_in(session: &str, arguments: &[&str]) {
    let session = session.replace('\r', "");
    let commands: Vec<&str> = session
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    let output = emu6502(arguments, &(commands.join("\n") + "\n"));
    let output = String::from_utf8(output.stdout).unwrap();
    let replies = output.split("\n> ").skip(1);
    let answers: String = commands
        .iter()
        .zip(replies)
        .map(|(command, reply)| format!("> {command}\n{reply}\n"))
        .collect();
    assert_eq!(answers, session);
}

#[test]
fn debug_continues_from_a_breakpoint_while_the_video_chip_has_the_bus() {
    // $C000: INC $FB; BIT $FB; JMP $C000. That takes 11 cycles, which don't
    // divide a line of the screen, so stops land on every part of one.
    let file = std::env::temp_dir().join(format!("emu6502-{}-bus.prg", std::process::id()));
    std::fs::write(
        &file,
        [0x00, 0xC0, 0xE6, 0xFB, 0x24, 0xFB, 0x4C, 0x00, 0xC0],
    )
    .unwrap();
    let commands = "poke fb 0\nbreak c000\n".to_owned() + &"continue\n".repeat(3000) + "mem fb 1\n";
    let output = emu6502(
        &["debug", file.to_str().unwrap(), "--machine", "c64"],
        &commands,
    );
    std::fs::remove_file(&file).unwrap();
    let output = String::from_utf8(output.stdout).unwrap();
    // 3000 is $0BB8. The first stop comes after one time round, as it starts
    // there.
    assert!(
        output.contains("\n> 00FB  B8 "),
        "{}",
        &output[output.len() - 200..]
    );
}

/// An MMC1 cartridge with 8 banks. The last one's program switches to bank 2,
/// whose routine at $8000 puts 2 in memory, then to bank 1, where the same
/// address puts 1 there. Then it waits. Bank 0, which shows first, has a routine that
/// nothing calls.
fn cartridge() -> String {
    let mut rom = vec![0u8; 8 * 0x4000];
    rom[0x40..0x43].copy_from_slice(&[0xA5, 0x11, 0x60]);
    rom[0x4000..0x4005].copy_from_slice(&[0xA9, 0x01, 0x85, 0x10, 0x60]);
    rom[0x8000..0x8005].copy_from_slice(&[0xA9, 0x02, 0x85, 0x10, 0x60]);
    let last = 7 * 0x4000;
    #[rustfmt::skip]
    let program = [
        0xA9, 0x02, 0x20, 0x10, 0xC0,       // C000 LDA #2, JSR switch
        0xA9, 0x01, 0x20, 0x10, 0xC0,       // C005 LDA #1, JSR switch
        0x4C, 0x0A, 0xC0, 0, 0, 0,          // C00A JMP to itself
        0x8D, 0x00, 0xE0, 0x4A,             // C010 five writes, a bit at a time
        0x8D, 0x00, 0xE0, 0x4A,
        0x8D, 0x00, 0xE0, 0x4A,
        0x8D, 0x00, 0xE0, 0x4A,
        0x8D, 0x00, 0xE0,
        0x4C, 0x00, 0x80,                   // JMP $8000, which returns
    ];
    rom[last..last + program.len()].copy_from_slice(&program);
    rom[last + 0x3FFC..last + 0x3FFE].copy_from_slice(&[0x00, 0xC0]);
    let header = [
        b'N', b'E', b'S', 0x1A, 8, 0, 0x12, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    self::program("game.nes", &[&header[..], &rom].concat())
}

#[test]
fn nes_files_run_on_an_nes_without_being_told() {
    let file = cartridge();
    let result: Value =
        serde_json::from_str(&text(&["run", &file, "--json", "--max-cycles", "2000"])).unwrap();
    assert_eq!(result["stop"], "cycle_limit");
    // It waits in a jump to itself, which has three bytes.
    let pc = result["registers"]["pc"].as_u64().unwrap();
    assert!((0xC00A..=0xC00C).contains(&pc), "{pc:04X}");
    let trace = text(&["trace", &file, "--max-cycles", "200"]);
    assert!(trace.contains("7:C000  A9 02     LDA #$02"), "{trace}");
    assert!(trace.contains("2:8000  A9 02     LDA #$02"), "{trace}");
    assert!(trace.contains("1:8000  A9 01     LDA #$01"), "{trace}");
}

#[test]
fn a_cartridge_is_described() {
    let file = cartridge();
    let output = text(&["cartridge", &file]);
    for expected in [
        "MMC1 board (mapper 1)",
        "128 KB of program ROM, in 8 banks of 16 KB",
        "8 KB of program RAM, kept by a battery",
        "8 KB of picture RAM, in 2 banks of 4 KB",
        "8000-BFFF  program ROM, bank 0 of 0-7",
        "C000-FFFF  program ROM, bank 7 of 0-7, always",
    ] {
        assert!(output.contains(expected), "{expected}\n{output}");
    }
    let facts: Value = serde_json::from_str(&text(&["cartridge", &file, "--json"])).unwrap();
    assert_eq!(facts["mapper"], 1);
    assert_eq!(facts["battery"], true);
    assert_eq!(facts["program_rom"], 0x20000);
    assert_eq!(facts["program_windows"][2]["bank"], 7);
    assert_eq!(facts["program_windows"][2]["fixed"], true);

    let problem = failure(&["cartridge", &fibonacci()]);
    assert!(problem.contains("not an NES cartridge"), "{problem}");
}

#[test]
fn debug_shows_banks_and_stops_in_one_of_them() {
    let file = cartridge();
    let output = debug(
        &file,
        "break 1:8000\ncontinue\nbanks\nbreak\ndelete 1:8000\nbreak\n",
    );
    // Bank 2 comes first, and goes by.
    assert!(output.contains("Will stop at 1:$8000."), "{output}");
    assert!(output.contains("1:8000  A9 01     LDA #$01"), "{output}");
    assert!(!output.contains("2:8000"), "{output}");
    assert!(
        output.contains("8000-BFFF  program ROM, bank 1 of 0-7"),
        "{output}"
    );
    assert!(
        output.contains("bank 2 to 1 at 8000, by 7:C020"),
        "{output}"
    );
    assert!(
        output.contains("Will no longer stop at 1:$8000."),
        "{output}"
    );
    assert!(output.contains("No breakpoints."), "{output}");
}

#[test]
fn a_step_waits_for_sprites_to_be_copied() {
    // LDA #2, STA $4014, INX, INX, at $C000
    let mut file = b"NES\x1A\x01\x01".to_vec();
    file.resize(16 + 0x6000, 0);
    file[16..23].copy_from_slice(&[0xA9, 0x02, 0x8D, 0x14, 0x40, 0xE8, 0xE8]);
    file[16 + 0x3FFC..16 + 0x3FFE].copy_from_slice(&[0x00, 0xC0]);
    let output = debug(&self::program("sprites.nes", &file), "step 3\nstep\n");
    let steps: Vec<_> = output.lines().filter(|line| line.contains("X=")).collect();
    assert!(steps[1].contains("X=01"), "{output}");
    assert!(steps[2].contains("X=02"), "{output}");
}

#[test]
fn banks_are_only_for_machines_that_have_them() {
    let output = debug(&fibonacci(), "banks\n");
    assert!(
        output.contains("This machine has no banks to switch."),
        "{output}"
    );
}

#[test]
fn disasm_lists_what_is_in_view_or_one_bank() {
    let file = cartridge();
    let output = text(&["disasm", &file]);
    assert!(output.starts_with("0:8000"), "{output}");
    assert!(output.contains("7:C000  A9 02     LDA #$02"));
    let output = text(&["disasm", &file, "--bank", "2"]);
    assert!(output.starts_with("2:8000  A9 02     LDA #$02"), "{output}");
    assert!(!output.contains("7:C000"));
    let line: Value = serde_json::from_str(
        text(&["disasm", &file, "--bank", "2", "--json"])
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(line["bank"], 2);
    assert!(failure(&["disasm", &file, "--bank", "8"]).contains("banks 0 to 7"));
    assert!(failure(&["disasm", &fibonacci(), "--bank", "1"]).contains(".nes"));
}

#[test]
fn an_nes_picture_is_saved() {
    let file = cartridge();
    let png = program("nes.png", &[]);
    text(&["screen", &file, "--frames", "3", "--png", &png]);
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&png).unwrap()));
    let info = decoder.read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (256, 240));
    assert!(failure(&["screen", &file]).contains("--png"));
}

/// Sprite 0 on at 100, 100, with its shape from $0340, then JMP to itself. The
/// screen is left as the C64 starts with it.
fn sprite_program(name: &str) -> String {
    let mut code = Vec::new();
    for (value, address) in [
        (0x0D, 0x07F8u16),
        (0xFF, 0x0340),
        (100, 0xD000),
        (100, 0xD001),
        (1, 0xD015),
        (7, 0xD027),
    ] {
        code.extend([0xA9, value, 0x8D, address as u8, (address >> 8) as u8]);
    }
    c64_program(name, &code)
}

#[test]
fn debug_shows_the_line_and_the_sprites() {
    let file = sprite_program("sprites-debug.prg");
    // Two frames in, stop at cycle 58 of line 100, where sprite 0 has just been
    // looked up. The C64 has already started up, so where it is varies.
    let trace = text(&[
        "trace",
        &file,
        "--machine",
        "c64",
        "--cycles",
        "--json",
        "--max-cycles",
        "60000",
    ]);
    let before = trace.lines().skip(39_312).position(|line| {
        let cycle: Value = serde_json::from_str(line).unwrap();
        cycle["video_chip"]["line"] == 100 && cycle["video_chip"]["cycle"] == 58
    });
    let cycles = 39_312 + before.unwrap() + 1;
    let output = emu6502(
        &["debug", &file, "--machine", "c64"],
        &format!("tick {cycles}\nline\nsprites\n"),
    );
    let output = String::from_utf8(output.stdout).unwrap();
    let shown = output.split("\n> ").nth(2).unwrap();
    for expected in [
        "Line 100, cycle 58 of 63.",
        "  11-15   ",
        "to keep memory from forgetting",
        "  16-54   various    dots of the picture",
        "  58      07F8       where sprite 0's shape is",
        "0340       dots of sprite 0",
        "waits",
    ] {
        assert!(shown.contains(expected), "missing {expected:?} in {shown}");
    }
    let sprites = output.split("\n> ").nth(3).unwrap();
    assert!(
        sprites.contains("  0       100   100   0340   color 7"),
        "{sprites}"
    );
}

#[test]
fn trace_says_what_the_video_chip_did_on_each_cycle() {
    let file = sprite_program("sprites-trace.prg");
    let output = text(&[
        "trace",
        &file,
        "--machine",
        "c64",
        "--cycles",
        "--json",
        "--max-cycles",
        "60000",
    ]);
    let cycles: Vec<Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let at = |line: u16, cycle: u8| {
        let mut later = cycles[39_312..].iter().map(|it| &it["video_chip"]);
        later
            .find(|it| it["line"] == line && it["cycle"] == cycle)
            .unwrap()
    };
    assert_eq!(
        *at(100, 58),
        serde_json::json!({
            "line": 100,
            "cycle": 58,
            "first": { "purpose": "sprite_pointer", "sprite": 0, "address": 0x07F8, "value": 0x0D },
            "second": { "purpose": "sprite_shape", "sprite": 0, "address": 0x0340, "value": 0xFF },
            "asked_to_wait": true,
            "waited": true,
        })
    );
    assert_eq!(at(100, 20)["first"]["purpose"], "dots");
    assert_eq!(at(100, 20)["second"], Value::Null);
    // Only a C64 has one.
    let flat = text(&["trace", &fibonacci(), "--cycles", "--json"]);
    assert!(!flat.contains("video_chip"), "{flat}");
}

#[test]
fn the_line_and_sprites_are_only_for_a_c64() {
    let output = debug(&fibonacci(), "line\nsprites\n");
    let problem = "This is about the C64's video chip. Add --machine c64.";
    assert_eq!(output.matches(problem).count(), 2, "{output}");
}

/// A cartridge that plays 440 waves a second on its first pulse, and 220 on its
/// triangle, forever.
fn tune() -> String {
    let mut code = Vec::new();
    for (register, value) in [
        (0x15, 0x05),
        (0x00, 0xBF),
        (0x02, 253),
        (0x03, 0x00),
        (0x08, 0xFF),
        (0x0A, 253),
        (0x0B, 0x00),
    ] {
        code.extend([0xA9, value, 0x8D, register, 0x40]); // LDA, STA
    }
    let end = 0xC000 + code.len() as u16;
    code.push(0x4C); // JMP to itself
    code.extend(end.to_le_bytes());
    let mut file = b"NES\x1A\x01\x01".to_vec();
    file.resize(16 + 0x6000, 0);
    file[16..16 + code.len()].copy_from_slice(&code);
    file[16 + 0x3FFC..16 + 0x3FFE].copy_from_slice(&[0x00, 0xC0]);
    program("tune.nes", &file)
}

/// The rate and the samples in a WAV file, once its header has been checked.
fn read_wav(path: &str) -> (u32, Vec<i16>) {
    let file = std::fs::read(path).unwrap();
    let two = |at: usize| u16::from_le_bytes([file[at], file[at + 1]]);
    let four = |at: usize| two(at) as u32 | (two(at + 2) as u32) << 16;
    assert_eq!(&file[0..4], b"RIFF");
    assert_eq!(four(4) as usize, file.len() - 8);
    assert_eq!(&file[8..16], b"WAVEfmt ");
    assert_eq!(
        (four(16), two(20), two(22)),
        (16, 1, 1),
        "plain, one channel"
    );
    let rate = four(24);
    assert_eq!((four(28), two(32), two(34)), (rate * 2, 2, 16));
    assert_eq!(&file[36..40], b"data");
    assert_eq!(four(40) as usize, file.len() - 44);
    let samples = file[44..].chunks(2);
    let samples = samples.map(|pair| i16::from_le_bytes([pair[0], pair[1]]));
    (rate, samples.collect())
}

/// How many waves there are, by how often they go from below the middle to above.
fn waves(samples: &[i16]) -> usize {
    let rises = samples.windows(2).filter(|it| it[0] < 0 && it[1] >= 0);
    rises.count()
}

#[test]
fn sound_saves_what_a_program_plays() {
    let (file, wav) = (tune(), program("tune.wav", &[]));
    let output = text(&["sound", &file, "--seconds", "2", "--wav", &wav]);
    assert!(output.is_empty(), "{output}");
    let (rate, samples) = read_wav(&wav);
    assert_eq!((rate, samples.len()), (48_000, 96_000));
    assert!(samples.iter().any(|&sample| sample > 2_000));

    // Ten seconds unless told otherwise, and any rate.
    text(&["sound", &file, "--rate", "44100", "--wav", &wav]);
    let (rate, samples) = read_wav(&wav);
    assert_eq!((rate, samples.len()), (44_100, 441_000));
}

#[test]
fn sound_can_leave_voices_out() {
    let (file, wav) = (tune(), program("voices.wav", &[]));
    let listen = |mute: &str| {
        text(&[
            "sound",
            &file,
            "--seconds",
            "2",
            "--mute",
            mute,
            "--wav",
            &wav,
        ]);
        read_wav(&wav).1[48_000..].to_vec()
    };
    assert!(waves(&listen("triangle")).abs_diff(440) <= 1);
    assert!(waves(&listen("pulse-1,noise")).abs_diff(220) <= 1);
    assert!(listen("Pulse-1,TRIANGLE").iter().all(|&sample| sample == 0));

    let problem = failure(&["sound", &file, "--mute", "drums", "--wav", &wav]);
    let expected = "no voice called 'drums'. It has pulse-1, pulse-2, triangle, noise, recording";
    assert!(problem.contains(expected), "{problem}");
}

#[test]
fn saving_never_replaces_the_program_itself() {
    let game = tune();
    let before = std::fs::read(&game).unwrap();
    // The same file by another path, too.
    let path = Path::new(&game);
    let folder = path.parent().unwrap();
    let roundabout = folder.join(".").join(path.file_name().unwrap());
    for file in [path, &roundabout] {
        let file = file.to_str().unwrap();
        for save in [["sound", "--wav"], ["screen", "--png"]] {
            let problem = failure(&[save[0], &game, save[1], file]);
            assert!(problem.contains("is the program itself"), "{problem}");
            assert!(std::fs::read(&game).unwrap() == before, "{save:?} {file}");
        }
    }
    let prg = fibonacci();
    let problem = failure(&["screen", &prg, "--png", &prg]);
    assert!(problem.contains("is the program itself"), "{problem}");
}

/// A hard link is another name for the same bytes, and neither name leads to the other.
#[test]
fn saving_never_replaces_a_file_by_its_other_name() {
    let (tune, rom) = (c64_tune(), program("linked.rom", &[0xEA; 0x2000]));
    for (file, what) in [(&tune, "the program itself"), (&rom, "a ROM that it reads")] {
        let before = std::fs::read(file).unwrap();
        let link = format!("{file}.link");
        let _ = std::fs::remove_file(&link);
        std::fs::hard_link(file, &link).unwrap();
        for save in [["sound", "--wav"], ["screen", "--png"]] {
            let problem = failure(&[save[0], &tune, "--kernal", &rom, save[1], &link]);
            assert!(problem.contains(what), "{problem}");
            assert!(std::fs::read(file).unwrap() == before, "{save:?} {what}");
        }
    }
}

#[test]
fn saving_never_replaces_a_rom_it_was_given() {
    let tune = c64_tune();
    for (option, size) in [
        ("--kernal", 0x2000),
        ("--basic", 0x2000),
        ("--characters", 0x1000),
    ] {
        let rom = program(&format!("my{option}.rom"), &vec![0xEA; size]);
        for save in [["sound", "--wav"], ["screen", "--png"]] {
            let problem = failure(&[save[0], &tune, option, &rom, save[1], &rom]);
            assert!(problem.contains("is a ROM that it reads"), "{problem}");
            assert!(
                std::fs::read(&rom).unwrap() == vec![0xEA; size],
                "{save:?} {option}"
            );
        }
    }
}

/// A C64 program that plays 440 waves a second on its first voice and 220 on its third, forever.
fn c64_tune() -> String {
    let mut code = vec![0x00, 0xC0]; // Loads at $C000
    for (register, value) in [
        (0x18, 0x0F),
        (0x00, 0x44),
        (0x01, 0x1D),
        (0x06, 0xF0),
        (0x04, 0x21),
        (0x0E, 0xA2),
        (0x0F, 0x0E),
        (0x14, 0xF0),
        (0x12, 0x11),
    ] {
        code.extend([0xA9, value, 0x8D, register, 0xD4]); // LDA, STA
    }
    let end = 0xC000 + code.len() as u16 - 2;
    code.push(0x4C); // JMP to itself
    code.extend(end.to_le_bytes());
    program("tune.prg", &code)
}

#[test]
fn sound_saves_what_a_c64_program_plays() {
    let (file, wav) = (c64_tune(), program("c64.wav", &[]));
    let listen = |mute: &str| {
        let rest = ["--seconds", "2", "--mute", mute, "--wav", &wav];
        text(&[&["sound", &file][..], &rest].concat());
        let (rate, samples) = read_wav(&wav);
        assert_eq!((rate, samples.len()), (48_000, 96_000));
        samples[48_000..].to_vec()
    };
    assert!(waves(&listen("voice-3")).abs_diff(440) <= 1);
    assert!(waves(&listen("Voice-1,voice-2")).abs_diff(220) <= 1);
    let problem = failure(&["sound", &file, "--mute", "noise", "--wav", &wav]);
    let expected = "no voice called 'noise'. It has voice-1, voice-2, voice-3";
    assert!(problem.contains(expected), "{problem}");
}

#[test]
fn sound_writes_nothing_without_a_program() {
    let wav = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("never-written.wav");
    let name = wav.to_str().unwrap();
    let raw = program("raw.bin", &[0xEA]);
    let problem = failure(&["sound", &raw, "--wav", name]);
    assert!(
        problem.contains("say where it goes with --load"),
        "{problem}"
    );
    assert!(!wav.exists());
}

/// A file of names and comments, as the page saves them.
fn names(text: &str) -> String {
    program("game.names", text.as_bytes())
}

fn debug_with_names(file: &str, text: &str, commands: &str) -> String {
    let output = emu6502(&["debug", file, "--names", &names(text)], commands);
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn debug_uses_names_and_comments_from_a_file() {
    let text = "0010 total 1\n0604 add_up code\n0606 ; and then this\n";
    let output = debug_with_names(
        &calling(),
        text,
        "dis 0600 4\nbreak add_up if total = 0\ncontinue\nbreak\nstep\nuses total\nmem total 1\n",
    );
    for expected in [
        "0600  20 04 06  JSR add_up\n",
        "\nadd_up:\n0604  E6 10     INC total\n",
        "  ; and then this\n",
        "Will stop at $0604 if $0010 = 00.\n",
        "Breakpoint.\n",
        "changes   0604  E6 10     INC total\n",
        "> 0010  01 ",
    ] {
        assert!(output.contains(expected), "{expected}\n\n{output}");
    }
}

#[test]
fn debug_can_name_and_comment() {
    let output = debug(
        &calling(),
        "name\nname 0604 add_up\nnote add_up once for; each\nname\nnote\nname 10 Add_Up\n\
         name add_up bump\ndis 0600 1\nname bump\nnote 0604\nnote 0604\nname 0604\nname a b c\n",
    );
    let replies: Vec<&str> = output.split("\n> ").skip(1).collect();
    let expected = [
        "Nothing has a name yet. Give one with: name 10f3 move_raider",
        "0604 is now called add_up.",
        "Wrote that at 0604.",
        "0604 add_up code ; once for; each",
        "0604 add_up code ; once for; each",
        "'Add_Up' is already the name of 0604.",
        "0604 is now called bump. It was add_up.",
        "0600  20 04 06  JSR bump",
        "0604 is no longer called bump.",
        "Took this away from 0604: once for; each",
        "There is no comment at 0604.",
        "0604 has no name.",
        "That is not how name works. Type help to see.",
    ];
    for (reply, expected) in replies.iter().zip(expected) {
        assert_eq!(reply.trim_end(), expected, "{output}");
    }
}

#[test]
fn debug_says_what_is_wrong_with_a_file_of_names() {
    let file = names("0010 total\n\n0604 add up\n");
    let problem = failure(&["debug", &calling(), "--names", &file]);
    assert!(
        problem.contains("line 3: 'up' should be code, or how many bytes it has"),
        "{problem}"
    );
    assert!(problem.contains(&file), "{problem}");
    let problem = failure(&["debug", &calling(), "--names", "no-such-file"]);
    assert!(problem.contains("cannot read no-such-file"), "{problem}");
}

/// Our own programs have a file of names each, with the same lines.
#[test]
fn debug_reads_the_names_that_come_with_our_programs() {
    let games = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/turnip-patrol");
    let path = |name: &str| games.join(name).to_str().unwrap().to_string();
    let (program, labels) = (path("turnip-patrol.prg"), path("turnip-patrol.labels"));
    let arguments = ["debug", &program, "--machine", "c64", "--names", &labels];
    let output = emu6502(&arguments, "until move_raider\nuses raider_spot\n");
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(output.contains("\nmove_raider:\n"), "{output}");
    assert!(output.contains("raider_spot,X\n"), "{output}");
}

/// Each bank of a cartridge can have its own.
#[test]
fn debug_names_what_is_in_one_bank() {
    let output = debug(
        &mmc3(),
        "name 0:8000 first\nname 1:8000 second\nname 0:8000 second\nbreak second\ndis first 1\ndis second 1\nname\n",
    );
    for expected in [
        "0:8000 is now called first.",
        "1:8000 is now called second.",
        "0:8000 is now called second. It was first.",
        "0:8000 second",
        "1:8000 second",
    ] {
        assert!(output.contains(expected), "{expected}\n\n{output}");
    }
}

/// A name says which bank it is in, so several addresses do too, and a bank in front has to agree.
#[test]
fn debug_keeps_the_bank_of_names_everywhere() {
    let text = "0:8000 first\n0:8010 last\n1:8100 first\n1:8200 end\n";
    let output = debug_with_names(
        &cartridge(),
        text,
        "break first-last\nbreak 1:first\nbreak 0:first\nbreak first-8020\nbreak 2:first\n\
         break first-end\nbreak 1:first-end\n",
    );
    let replies: Vec<&str> = output.split("\n> ").skip(1).collect();
    let expected = [
        "Will stop at 0:$8000-$8010.",
        "Will stop at 1:$8100.",
        "Will stop at 0:$8000.",
        "Will stop at 0:$8000-$8020.",
        "'first' is at 0:$8000, not in bank 2.",
        "'first' is at 0:$8000 and 'end' at 1:$8200, which are never there together.",
        "Will stop at 1:$8100-$8200.",
    ];
    for (reply, expected) in replies.iter().zip(expected) {
        assert_eq!(reply.trim_end(), expected, "{output}");
    }
}

/// A condition reads whatever shows when it is asked, so it can't be about one bank.
#[test]
fn debug_has_no_conditions_about_one_bank() {
    let output = debug_with_names(
        &cartridge(),
        "1:8000 signature\n0010 total\n",
        "break C000 if signature = 42\nbreak C000 if total = 2\n",
    );
    assert!(
        output.contains(
            "'signature' is only in bank 1, and a condition reads whichever bank shows. \
             To do that, use its address, 8000."
        ),
        "{output}"
    );
    assert!(
        output.contains("Will stop at $C000 if $0010 = 02."),
        "{output}"
    );
}

/// What a file says is code counts while its bank shows.
#[test]
fn debug_finds_code_in_the_bank_that_shows() {
    let commands = "uses 11\nbreak 1:8000\ncontinue\nuses 11\n";
    let output = debug_with_names(&cartridge(), "0:8040 idle code\n", commands);
    let replies: Vec<&str> = output.split("\n> ").skip(1).collect();
    assert!(
        replies[0].starts_with("reads     0:8040  A5 11"),
        "{output}"
    );
    assert!(replies[3].starts_with("Nothing found names"), "{output}");
    let without = debug(&cartridge(), "uses 11\n");
    assert!(without.contains("Nothing found names"), "{without}");
}

#[test]
fn debug_keeps_every_name_when_someone_comments() {
    let text = "0604 add_up code\n0604 bump code\n";
    let output = debug_with_names(
        &calling(),
        text,
        "note add_up twice\nbreak add_up\nbreak bump\n",
    );
    assert_eq!(output.matches("Will stop at $0604.").count(), 2, "{output}");
}
