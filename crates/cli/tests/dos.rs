//! Runs the real `emu6502` program with programs for DOS, as a person or script would.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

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

fn printed(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn errors(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n")
}

/// Run something that should go well.
#[track_caller]
fn text(arguments: &[&str]) -> String {
    let output = emu6502(arguments, "");
    assert!(output.status.success(), "{}", errors(&output));
    printed(&output)
}

/// Run something that shouldn't, for what it says about that.
#[track_caller]
fn failure(arguments: &[&str]) -> String {
    let output = emu6502(arguments, "");
    assert!(!output.status.success(), "{}", printed(&output));
    errors(&output)
}

fn json(arguments: &[&str]) -> Value {
    serde_json::from_str(&text(arguments)).unwrap()
}

fn in_project(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.join(path).to_str().unwrap().into()
}

/// One of the programs that come with this project.
fn tool(name: &str) -> String {
    match name {
        "COUNT.EXE" => in_project("crates/roms/dos/COUNT.EXE"),
        "CROSSING.COM" => in_project("crates/roms/crossing/CROSSING.COM"),
        "KEEPER.EXE" => in_project("crates/roms/keepers-light/KEEPER.EXE"),
        _ => in_project(&format!("crates/roms/ms-dos/{name}")),
    }
}

/// A new folder with these files.
fn folder(files: &[(&str, &[u8])]) -> String {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let number = MADE.fetch_add(1, Ordering::Relaxed);
    let name = format!("dos-{}-{number}", std::process::id());
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    // An earlier run may have left one, as numbers of processes come round again.
    if path.exists() {
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir(&path).unwrap();
    for (name, contents) in files {
        fs::write(path.join(name), contents).unwrap();
    }
    path.to_str().unwrap().into()
}

const FRUIT: &[u8] = b"pear 3\nApple 12\nfig 7\n";

const HELLO: &[u8] = b".MODEL SMALL\r
.STACK 64\r
.DATA\r
text DB 'Hello', 13, 10, '$'\r
.CODE\r
start: mov ax, @DATA\r
mov ds, ax\r
mov dx, OFFSET text\r
mov ah, 9\r
int 21h\r
mov ax, 4C03h\r
int 21h\r
END start\r
";

#[test]
fn a_program_reads_a_file_as_if_it_was_typed() {
    let names = folder(&[("names.txt", FRUIT)]) + "/names.txt";
    let sorted = text(&["run", &tool("SORT.EXE"), "--input", &names]);
    let lines: Vec<&str> = sorted.split_whitespace().collect();
    assert_eq!(lines, ["Apple", "12", "fig", "7", "pear", "3"]);
}

#[test]
fn a_program_reads_what_is_piped_to_it() {
    let output = emu6502(&["run", &tool("SORT.EXE"), "--", "/R"], "a\nc\nb\n");
    assert!(output.status.success());
    let sorted = printed(&output);
    assert_eq!(
        sorted.split_whitespace().collect::<Vec<_>>(),
        ["c", "b", "a"]
    );
}

#[test]
fn a_program_that_looks_before_it_reads_gets_what_is_piped() {
    // Prints ? if DOS 0B says that nothing is typed. If not, whatever DOS 06 gives it.
    let program = [
        0xB4, 0x0B, 0xCD, 0x21, 0x08, 0xC0, 0x74, 0x10, 0xB4, 0x06, 0xB2, 0xFF, 0xCD, 0x21, 0x74,
        0x0E, 0x88, 0xC2, 0xB4, 0x02, 0xCD, 0x21, 0xEB, 0xF0, 0xB2, 0x3F, 0xB4, 0x02, 0xCD, 0x21,
        0xCD, 0x20,
    ];
    let folder = folder(&[("look.com", &program), ("typed.txt", b"hi\n")]);
    let program = folder.clone() + "/look.com";
    assert_eq!(printed(&emu6502(&["run", &program], "hi\n")), "hi\n");
    assert_eq!(printed(&emu6502(&["run", &program], "")), "?");
    let typed = folder + "/typed.txt";
    assert_eq!(text(&["run", &program, "--input", &typed]), "hi\n");
}

#[cfg(unix)]
#[test]
fn a_link_in_a_folder_is_left_out() {
    let outside = folder(&[("secret.txt", FRUIT)]);
    let files = folder(&[("fruit.txt", FRUIT)]);
    let link = Path::new(&files).join("link.txt");
    std::os::unix::fs::symlink(Path::new(&outside).join("secret.txt"), link).unwrap();
    let count = tool("COUNT.EXE");
    let output = emu6502(&["run", &count, "--folder", &files, "--", "link.txt"], "");
    assert!(!printed(&output).contains("3 lines"));
    assert!(errors(&output).contains("Left out, as they are links: link.txt\n"));
    let answer = text(&["run", &count, "--folder", &files, "--", "fruit.txt"]);
    assert_eq!(answer, "3 lines, 6 words, 22 bytes\n");
}

#[test]
fn a_program_finds_the_files_of_a_folder() {
    let files = folder(&[("fruit.txt", FRUIT)]);
    let count = tool("COUNT.EXE");
    let answer = text(&["run", &count, "--folder", &files, "--", "FRUIT.TXT"]);
    assert_eq!(answer, "3 lines, 6 words, 22 bytes\n");
}

#[test]
fn the_code_that_a_program_ends_with_is_not_a_failure_of_ours() {
    let output = emu6502(&["run", &tool("COUNT.EXE")], "");
    assert!(output.status.success());
    assert!(printed(&output).starts_with("Which file?"));
    assert_eq!(errors(&output), "The program ended with code 1.\n");
}

#[test]
fn run_can_answer_in_json() {
    let files = folder(&[("fruit.txt", FRUIT)]);
    let count = tool("COUNT.EXE");
    let result = json(&[
        "run",
        &count,
        "--json",
        "--folder",
        &files,
        "--",
        "fruit.txt",
    ]);
    assert_eq!(result["stop"], "finished");
    assert_eq!(result["exit_code"], 0);
    assert_eq!(result["printed"], "3 lines, 6 words, 22 bytes\r\n");
    assert_eq!(result["registers"]["eax"], 0x4C00);
    assert!(result["instructions"].as_u64().unwrap() > 100);
    assert_eq!(result["files"].as_array().unwrap().len(), 0);
}

#[test]
fn files_are_only_saved_where_you_say_and_never_replaced() {
    let source = folder(&[("hello.asm", HELLO)]);
    let masm = tool("MASM.EXE");
    let output = emu6502(&["run", &masm, "--folder", &source, "--", "hello;"], "");
    assert!(output.status.success(), "{}", errors(&output));
    assert!(errors(&output).contains("HELLO.OBJ was made."));
    assert_eq!(fs::read_dir(&source).unwrap().count(), 1);

    let object = folder(&[]);
    let save = [
        "run",
        &masm,
        "--folder",
        &source,
        "--save-changes",
        &object,
        "--",
        "hello;",
    ];
    text(&save);
    assert!(Path::new(&object).join("HELLO.OBJ").exists());
    fs::write(Path::new(&object).join("HELLO.OBJ"), "mine").unwrap();
    assert!(failure(&save).contains("already has HELLO.OBJ"));
    assert_eq!(
        fs::read(Path::new(&object).join("HELLO.OBJ")).unwrap(),
        b"mine"
    );
}

/// Write a program, assemble and link it, and run it.
#[test]
fn a_program_can_be_built_here() {
    let [source, object, program] = [folder(&[("hello.asm", HELLO)]), folder(&[]), folder(&[])];
    let masm = tool("MASM.EXE");
    text(&[
        "run",
        &masm,
        "--folder",
        &source,
        "--save-changes",
        &object,
        "--",
        "hello;",
    ]);
    let link = tool("LINK.EXE");
    text(&[
        "run",
        &link,
        "--folder",
        &object,
        "--save-changes",
        &program,
        "--",
        "hello;",
    ]);
    let hello = Path::new(&program).join("HELLO.EXE");
    let output = emu6502(&["run", hello.to_str().unwrap()], "");
    assert_eq!(printed(&output), "Hello\n");
    assert_eq!(errors(&output), "The program ended with code 3.\n");
}

#[test]
fn trace_can_print_only_what_a_program_asks_for() {
    let files = folder(&[("fruit.txt", FRUIT)]);
    let count = tool("COUNT.EXE");
    let listed = text(&[
        "trace",
        &count,
        "--requests",
        "--folder",
        &files,
        "--",
        "fruit.txt",
    ]);
    let opened = listed.lines().find(|line| line.contains("open a file"));
    assert!(
        opened.is_some_and(|line| line.contains("fruit.txt")),
        "{listed}"
    );
    let listed = text(&[
        "trace",
        &count,
        "--requests",
        "--folder",
        &files,
        "--",
        "nope.txt",
    ]);
    assert!(listed.contains("there is no such file"), "{listed}");
    let arguments = [
        "trace",
        &count,
        "--requests",
        "--json",
        "--folder",
        &files,
        "--",
        "nope.txt",
    ];
    let listed = text(&arguments);
    let first: Value = serde_json::from_str(listed.lines().next().unwrap()).unwrap();
    assert_eq!(first["interrupt"], 0x21);
    assert_eq!(first["number"], 0x3D);
    assert_eq!(first["worked"], false);
    let last: Value = serde_json::from_str(listed.lines().last().unwrap()).unwrap();
    assert_eq!(
        (&last["number"], &last["worked"]),
        (&0x4C.into(), &true.into())
    );
}

/// The guide to our game shows this, and an address from its map.
#[test]
fn the_guide_to_keepers_light_is_true() {
    let guide = fs::read_to_string(in_project("roms/keepers-light/README.md")).unwrap();
    let guide = guide.replace("\r\n", "\n");
    let program = tool("KEEPER.EXE");
    let arguments = ["trace", &program, "--requests", "--max-cycles", "3000000"];
    let output = emu6502(&arguments, "");
    let listed = String::from_utf8(output.stdout).unwrap();
    let listed = listed.replace("\r\n", "\n");
    assert_eq!(listed.lines().count(), 11);
    assert!(guide.contains(&listed), "{listed}");

    let game = &emu6502_roms::dos::KEEPERS_LIGHT;
    let (segment, offset) = game.address_of("move_boat").unwrap();
    assert!(guide.contains(&format!("`{segment:04X}:{offset:04X}`")));
    assert!(guide.contains(&format!("> break {offset:04X}\n")));
    let commands = format!("break {offset:04X}\ncontinue\nmem ds:si 16\n");
    let output = emu6502(&["debug", &program], &commands);
    let printed = String::from_utf8(output.stdout).unwrap();
    // Its first word says that it is afloat.
    assert!(printed.contains("Breakpoint."), "{printed}");
    assert!(printed.contains("  01 00 "), "{printed}");
}

#[test]
fn trace_prints_each_instruction_with_the_registers_before_it() {
    let output = emu6502(&["trace", &tool("COUNT.EXE"), "--max-cycles", "3"], "");
    let listed = printed(&output);
    let first = listed.lines().next().unwrap();
    assert!(first.contains("0752:0000  B8 63 07"), "{listed}");
    assert!(
        first.contains("MOV AX,0763") && first.contains("AX=0000"),
        "{listed}"
    );
}

#[test]
fn disasm_lists_a_program_without_running_it() {
    let listed = text(&["disasm", &tool("COUNT.EXE")]);
    assert!(listed.contains("MOV AX,0763"), "{listed}");
    let listed = text(&["disasm", "--json", &tool("COUNT.EXE")]);
    let first: Value = serde_json::from_str(listed.lines().next().unwrap()).unwrap();
    assert_eq!(first["text"], "MOV AX,0763");
}

/// `MOV AX,4B00; INT 21`: run another program, which isn't there yet.
#[test]
fn a_request_that_is_not_there_stops_it_by_name() {
    let path = folder(&[("other.com", &[0xB8, 0x00, 0x4B, 0xCD, 0x21])]) + "/other.com";
    assert!(failure(&["run", &path]).contains("4B"));
    let output = emu6502(&["run", "--json", &path], "");
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["stop"], "unknown_request");
}

/// `JMP $`.
#[test]
fn a_program_that_never_ends_is_stopped() {
    let path = folder(&[("round.com", &[0xEB, 0xFE])]) + "/round.com";
    let message = failure(&["run", &path, "--max-cycles", "1000"]);
    assert!(
        message.contains("still running after 1000 instructions"),
        "{message}"
    );
}

#[test]
fn problems_are_explained() {
    let broken = folder(&[("broken.exe", b"MZ")]) + "/broken.exe";
    assert!(failure(&["run", &broken]).starts_with("error: "));
    let count = tool("COUNT.EXE");
    for arguments in [
        &["run", &count, "--machine", "c64"][..],
        &["run", &count, "--load", "0100"],
        &["run", &count, "--date", "yesterday"],
        &["run", &count, "--folder", "/no/such/folder"],
        &["sound", &count, "--wav", "sound.wav"],
        &["screen", &count, "--frames", "5"],
        &["screen", &count, "--seconds", "-1"],
        &["screen", &count, "--keys", "1:any"],
        &["screen", &count, "--keys", "enter"],
    ] {
        let message = failure(arguments);
        assert!(!message.contains("panicked"), "{arguments:?}: {message}");
    }
    // And what is only for DOS isn't quietly ignored elsewhere.
    let fibonacci = in_project("examples/fibonacci.prg");
    assert!(!failure(&["run", &fibonacci, "--folder", "."]).is_empty());
    assert!(!failure(&["screen", &fibonacci, "--seconds", "1"]).is_empty());
    assert!(!failure(&["screen", &fibonacci, "--keys", "1:a"]).is_empty());
}

/// Draws the characters of keys as they come, in graphics unless it is told not to.
const DRAWS: &[u8] = &[
    0x80, 0x3E, 0x80, 0x00, 0x00, // CMP BYTE [0080],0: were there arguments?
    0x75, 0x05, // JNZ to wait
    0xB8, 0x13, 0x00, 0xCD, 0x10, // MOV AX,0013; INT 10
    0xB4, 0x00, 0xCD, 0x16, // wait: MOV AH,0; INT 16
    0xB4, 0x0E, 0xB3, 0x04, 0xCD, 0x10, // MOV AH,0E; MOV BL,4; INT 10
    0xEB, 0xF4, // JMP to wait
];

fn picture(file: &str) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::BufReader::new(fs::File::open(file).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut dots = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut dots).unwrap();
    (reader.info().width, reader.info().height, dots)
}

#[test]
fn screen_presses_keys_and_saves_a_picture() {
    let folder = folder(&[("draws.com", DRAWS)]);
    let (file, png) = (folder.clone() + "/draws.com", folder + "/title.png");
    let keys = [
        "--seconds",
        "0.5",
        "--keys",
        "0.1:shift+a,0.3:b",
        "--png",
        &png,
    ];
    text(&[&["screen", &file][..], &keys].concat());
    let (width, height, dots) = picture(&png);
    assert_eq!((width, height), (320, 200));
    // Two red letters, and nothing after them.
    let is_red = |from: usize| (0..8).any(|y| dots[y * 320 + from..][..8].contains(&4));
    assert_eq!([0, 8, 16].map(is_red), [true, true, false]);
    assert!(dots.iter().all(|&dot| dot == 0 || dot == 4));

    // As text it can be printed.
    let output = text(&["screen", &file, "--keys", "0.1:shift+a,0.3:b", "--", "text"]);
    assert_eq!(output.lines().next(), Some("Ab"));
    assert_eq!(output.lines().count(), 25);
}

#[test]
fn a_picture_does_not_replace_the_input() {
    let folder = folder(&[("draws.com", DRAWS), ("keys.txt", b"ab")]);
    let (file, input) = (folder.clone() + "/draws.com", folder.clone() + "/keys.txt");
    let png = folder.clone() + "/./keys.txt"; // the same file by another name
    let message = failure(&["screen", &file, "--input", &input, "--png", &png]);
    assert!(message.contains("input"), "{message}");
    assert_eq!(fs::read(&input).unwrap(), b"ab");
}

#[test]
fn a_picture_without_png_is_only_mentioned() {
    let file = folder(&[("draws.com", DRAWS)]) + "/draws.com";
    let output = emu6502(&["screen", &file], "");
    assert!(output.status.success());
    assert_eq!(printed(&output), "");
    assert!(errors(&output).contains("--png"));
    // And run says where to see it.
    let output = emu6502(&["run", &file], "");
    assert!(
        errors(&output).contains("emu6502 screen"),
        "{}",
        errors(&output)
    );
}

#[test]
fn screen_shows_what_was_printed() {
    let files = in_project("crates/pc/tests/tools/files");
    let count = tool("COUNT.EXE");
    let output = text(&["screen", &count, "--folder", &files, "--", "fruit.txt"]);
    assert!(output.lines().next().unwrap().contains("lines"), "{output}");
}

/// Type a session's commands, and compare every answer.
#[track_caller]
fn answers_as_recorded(session: &str, arguments: &[&str]) {
    let session = session.replace('\r', "");
    let commands: Vec<&str> = session
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    let output = printed(&emu6502(arguments, &(commands.join("\n") + "\n")));
    let replies = output.split("\n> ").skip(1);
    let answers: String = commands
        .iter()
        .zip(replies)
        .map(|(command, reply)| format!("> {command}\n{reply}\n"))
        .collect();
    assert_eq!(answers, session);
}

#[test]
fn debug_answers_as_in_the_recorded_session() {
    let files = in_project("crates/pc/tests/tools/files");
    let count = tool("COUNT.EXE");
    let arguments = ["debug", &count, "--folder", &files, "--", "fruit.txt"];
    answers_as_recorded(include_str!("debug-session-dos.txt"), &arguments);
}

#[test]
fn debug_goes_through_a_change_of_mode_as_recorded() {
    let crossing = tool("CROSSING.COM");
    answers_as_recorded(
        include_str!("debug-session-crossing.txt"),
        &["debug", &crossing],
    );
}

#[test]
fn a_program_with_32_bit_code_runs_and_is_traced() {
    let crossing = tool("CROSSING.COM");
    let output = text(&["run", &crossing]);
    assert_eq!(output.lines().count(), 4, "{output}");
    let listed = text(&["trace", &crossing]);
    let wide = listed
        .lines()
        .find(|it| it.contains("INT 21") && it.starts_with("0008:"));
    assert!(
        wide.unwrap().starts_with("0008:00000151  CD 21 "),
        "{wide:?}"
    );
    // Each request once, from where DOS got it.
    let requests = text(&["trace", &crossing, "--requests"]);
    assert_eq!(requests.lines().count(), 6, "{requests}");

    let arguments = ["run", &crossing, "--json", "--until", "$7571"];
    let end = json(&arguments);
    assert_eq!(end["stop"], "address");
    assert_eq!(end["registers"]["protected"], true);
    assert_eq!(end["registers"]["eip"], 0x151);
    // Then it says where that is.
    let output = errors(&emu6502(&["run", &crossing, "--until", "$7571"], ""));
    assert!(output.contains("Stopped at 0008:00000151"), "{output}");
}

#[test]
fn a_program_that_switches_tasks_is_stopped_with_the_address() {
    let program = [
        0xFA, // CLI
        0x0F, 0x01, 0x16, 0x13, 0x01, // LGDT [0113]
        0x0F, 0x20, 0xC0, 0x0C, 0x01, 0x0F, 0x22, 0xC0, // the switch to protected mode
        0xEA, 0x00, 0x00, 0x08, 0x00, // JMP 0008:0000
        0x0F, 0x00, 0x39, 0x75, 0x00, 0x00, // the table's size and place
        0, 0, 0, 0, 0, 0, 0, 0, 0x67, 0, 0, 0, 0, 0x89, 0, 0, // a task
    ];
    let folder = folder(&[("TASK.COM", &program)]);
    let file = format!("{folder}/TASK.COM");
    let error = failure(&["run", &file]);
    assert!(error.contains("0742:010E"), "{error}");
    assert_eq!(json(&["run", &file, "--json"])["stop"], "task_switch");
}

/// The guide to Crossing shows parts of the recorded session, and what the program prints.
#[test]
fn the_guide_to_crossing_is_true() {
    let guide = fs::read_to_string(in_project("roms/crossing/README.md")).unwrap();
    let guide = guide.replace("\r\n", "\n");
    let session = include_str!("debug-session-crossing.txt").replace('\r', "");
    let blocks = guide.split("```\n").filter(|block| block.starts_with("> "));
    assert_eq!(blocks.clone().count(), 4);
    for block in blocks {
        assert!(session.contains(block), "{block}");
    }
    let printed = text(&["run", &tool("CROSSING.COM")]);
    assert!(guide.contains(&printed), "{printed}");
}

#[test]
fn debug_refuses_a_jump_to_where_there_is_no_segment() {
    let crossing = tool("CROSSING.COM");
    // Its code is in a segment of 64 KB then.
    let commands = "jump $200000\nuntil $7571\njump $200000\nregs\n";
    let output = printed(&emu6502(&["debug", &crossing], commands));
    let replies: Vec<&str> = output.split("\n> ").skip(1).collect();
    for reply in [replies[0], replies[2]] {
        assert!(reply.contains("$200000"), "{output}");
        assert!(reply.contains("no segment"), "{output}");
    }
    assert!(replies[3].contains("0008:00000151"), "{output}");
}

/// DOS answers with segments in AX, and a program keeps some as offsets.
#[test]
fn debug_takes_registers_on_both_sides_of_an_address() {
    let count = tool("COUNT.EXE");
    let commands =
        "set ax 0040\nset bx 10\nmem ax:0 1\nmem ax:bx 1\nmem ds:cs 1\nmem ip:0 1\nregs\n";
    let output = printed(&emu6502(&["debug", &count], commands));
    let replies: Vec<&str> = output.split("\n> ").skip(3).collect();
    assert!(replies[0].starts_with("0040:0000"), "{output}");
    assert!(replies[1].starts_with("0040:0010"), "{output}");
    assert!(replies[2].starts_with("0742:0752"), "{output}");
    assert!(!output.contains("is not an address"), "{output}");
}
