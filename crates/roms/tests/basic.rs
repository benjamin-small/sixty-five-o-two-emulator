//! Types at BASIC and reads its answers off the screen.

use emu6502_c64::{Key, Machine, Roms, C64};
use emu6502_roms::{open_roms, MICROSOFT_BASIC};

const CLEAR: &str = "print chr$(147)";

struct Basic {
    c64: C64,
}

impl Basic {
    /// BASIC as it starts, with its program still there.
    fn fresh() -> Self {
        let mut c64 = C64::new(open_roms());
        c64.load_program(MICROSOFT_BASIC.file).unwrap();
        let mut basic = Basic { c64 };
        // The KERNAL's own READY is still there for a moment.
        basic.frames(30);
        basic.wait_until_ready();
        basic
    }

    /// BASIC with nothing in memory.
    fn new() -> Self {
        let mut basic = Self::fresh();
        basic.line("new");
        basic
    }

    /// BASIC with a program typed in.
    fn with(program: &[&str]) -> Self {
        let mut basic = Self::new();
        for line in program {
            basic.type_line(line);
            basic.frames(4);
        }
        basic
    }

    fn at(&self, name: &str) -> u16 {
        MICROSOFT_BASIC.address_of(name).unwrap()
    }

    fn frames(&mut self, count: u32) {
        for _ in 0..count {
            self.c64.run_frame(|_| false);
        }
    }

    fn hold(&mut self, keys: &[Key], frames: u32) {
        for &key in keys {
            self.c64.keyboard.press(key);
            self.frames(1);
        }
        self.frames(frames);
        for &key in keys {
            self.c64.keyboard.release(key);
        }
        self.frames(3);
    }

    fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            let (key, shift) = Key::for_char(character).unwrap();
            if shift {
                self.hold(&[Key::LeftShift, key], 2);
            } else {
                self.hold(&[key], 2);
            }
        }
    }

    fn type_line(&mut self, text: &str) {
        self.type_text(text);
        self.hold(&[Key::Return], 2);
    }

    /// Whether it is waiting for a line: the cursor blinks below READY.
    fn ready(&self) -> bool {
        let blinking = self.c64.ram[0xCC] == 0;
        let rows = self.screen();
        blinking && rows.last().is_some_and(|row| row == "READY.")
    }

    fn wait_until_ready(&mut self) {
        for _ in 0..3000 {
            self.frames(1);
            if self.ready() {
                self.frames(3);
                return;
            }
        }
        panic!("never got back to READY:\n{}", self.screen().join("\n"));
    }

    /// The rows with something on them.
    fn screen(&self) -> Vec<String> {
        let rows = self.c64.text().into_iter();
        rows.map(|row| row.trim_end().to_string())
            .filter(|row| !row.is_empty())
            .collect()
    }

    /// Type a line on a clear screen, and return what it printed.
    fn line(&mut self, text: &str) -> Vec<String> {
        self.type_line(CLEAR);
        self.wait_until_ready();
        self.type_line(text);
        self.frames(2);
        self.wait_until_ready();
        let mut rows = self.screen();
        assert_eq!(rows.pop().as_deref(), Some("READY."));
        // READY from clearing the screen, and then the line, over a row or two.
        let typed = 1 + text.len().div_ceil(40);
        rows.split_off(typed)
    }

    fn run(&mut self) -> Vec<String> {
        self.line("run")
    }
}

fn says(text: &str) -> Vec<String> {
    text.split('\n').map(String::from).collect()
}

#[test]
fn adds_up() {
    assert_eq!(Basic::new().line("print 2+2"), says(" 4"));
}

#[test]
fn leaves_the_page_a_program_to_run() {
    let mut basic = Basic::fresh();
    let hello = basic.screen().join("\n");
    for part in ["MICROSOFT", "BYTES FREE", "TYPE RUN", "RUN/STOP", "NEW"] {
        assert!(hello.contains(part), "{part} isn't in:\n{hello}");
    }
    assert!(!hello.contains("COMMODORE BASIC"));

    assert_eq!(basic.line("list").len(), 2);
    basic.type_line("run");
    basic.frames(200);
    // It draws with two of the C64's shapes, two kinds of slanted line.
    let drawn = basic.c64.ram[0x0400..0x07E8].iter();
    let drawn = drawn.filter(|code| matches!(code, 77 | 78)).count();
    assert!(drawn > 200, "{drawn}");
    basic.hold(&[Key::RunStop], 5);
    basic.wait_until_ready();
    basic.line("new");
    assert_eq!(basic.line("list"), says("").split_off(1));
}

#[test]
fn has_room_for_programs() {
    let mut basic = Basic::new();
    let free = basic.line("print fre(0)")[0].trim().parse::<u32>().unwrap();
    assert!(free >= 28_000, "{free}");
    // From the usual place for BASIC programs, up to where BASIC itself is.
    assert_eq!(basic.line("print peek(43)+256*peek(44)"), says(" 2049"));
    let top = u32::from(basic.at("start"));
    assert_eq!(
        basic.line("print peek(55)+256*peek(56)"),
        says(&format!(" {top}"))
    );
    assert!(top - 2049 - free < 20);
}

#[test]
fn stops_and_continues() {
    let mut basic = Basic::with(&["10 a=a+1", "20 goto 10"]);
    basic.type_line("run");
    basic.frames(50);
    basic.hold(&[Key::RunStop], 5);
    basic.wait_until_ready();
    let screen = basic.screen().join("\n");
    assert!(screen.contains("\nBREAK IN "), "{screen}");

    let count = |basic: &mut Basic| -> u32 { basic.line("print a")[0].trim().parse().unwrap() };
    let before = count(&mut basic);
    assert!(before > 50);
    basic.type_line("cont");
    basic.frames(50);
    basic.hold(&[Key::RunStop], 5);
    basic.wait_until_ready();
    assert!(count(&mut basic) > before + 50);
}

#[test]
fn stop_gets_out_of_a_wait() {
    let mut basic = Basic::with(&["10 b=b+1:wait 49152,1:print \"done\""]);
    basic.type_line("run");
    basic.frames(30);
    basic.hold(&[Key::RunStop], 5);
    basic.wait_until_ready();
    let screen = basic.screen().join("\n");
    assert!(screen.contains("\nBREAK IN  10"), "{screen}");

    // CONT goes on waiting, and doesn't do what came before it again.
    basic.type_line("cont");
    basic.frames(30);
    assert!(!basic.ready());
    basic.c64.ram[49152] = 1;
    basic.wait_until_ready();
    assert!(basic.screen().contains(&"DONE".to_string()));
    assert_eq!(basic.line("print b"), says(" 1"));
}

#[test]
fn stop_gets_out_of_a_wait_typed_at_the_prompt() {
    let mut basic = Basic::with(&["10 stop", "20 print \"on we go\""]);
    basic.run();
    basic.type_line("wait 49152,1");
    basic.frames(30);
    assert!(!basic.ready());
    basic.hold(&[Key::RunStop], 5);
    basic.wait_until_ready();
    // The program that had stopped can still go on.
    assert_eq!(basic.line("cont"), says("ON WE GO"));
}

#[test]
fn a_number_too_big_for_val_damages_nothing() {
    // The text ends just below BASIC's own code.
    let mut basic = Basic::new();
    let start = usize::from(basic.at("start"));
    let before = basic.c64.ram[start..start + 3].to_vec();
    let mistake = says("?OVERFLOW ERROR");
    assert_eq!(basic.line("clr:print val(\"1e99\")"), mistake);
    assert_eq!(basic.c64.ram[start..start + 3], before);
    basic.line("a$=\"1e9\"+\"9\":b$=\"x\"+a$");
    assert_eq!(basic.line("print val(a$)"), mistake);
    assert_eq!(basic.line("print a$;b$"), says("1E99X1E99"));

    // The text is in the program.
    let mut basic = Basic::with(&["10 print val(\"1e99\"):print \"still here\""]);
    assert_eq!(basic.run(), says("?OVERFLOW ERROR IN  10"));
    let listed = says(" 10 PRINT VAL(\"1E99\"):PRINT \"STILL HERE\"");
    assert_eq!(basic.line("list"), listed);
    assert_eq!(basic.line("print val(\"12\")"), says(" 12"));
}

#[test]
fn sys_passes_registers_both_ways() {
    let mut basic = Basic::new();
    // The KERNAL prints the character in A.
    assert_eq!(basic.line("poke 780,65:sys 65490"), says("A"));

    // INX, DEY, ASL A, RTS. Doubling 129 leaves 2 and a carry.
    basic.c64.ram[0xC000..0xC004].copy_from_slice(&[0xE8, 0x88, 0x0A, 0x60]);
    basic.line("poke 780,129:poke 781,7:poke 782,9:sys 49152");
    assert_eq!(
        basic.line("print peek(780);peek(781);peek(782);peek(783)and1"),
        says(" 2  8  8  1")
    );

    // The carry goes in, too. ROL A, RTS.
    basic.c64.ram[0xC000..0xC002].copy_from_slice(&[0x2A, 0x60]);
    basic.line("poke 780,4:poke 783,1:sys 49152");
    assert_eq!(basic.line("print peek(780)"), says(" 9"));
}

#[test]
fn stop_and_restore_come_back_here() {
    let mut basic = Basic::with(&["10 a=a+1:goto 10"]);
    basic.type_line("run");
    basic.frames(30);
    basic.hold(&[Key::RunStop, Key::Restore], 5);
    basic.wait_until_ready();
    assert_eq!(basic.line("print 2+2"), says(" 4"));
    assert_eq!(basic.line("list"), says(" 10 A=A+1:GOTO 10"));
}

#[test]
fn restore_alone_does_nothing() {
    let mut basic = Basic::with(&["10 for i=1 to 500:next:print i"]);
    basic.type_line("run");
    basic.frames(5);
    for _ in 0..3 {
        basic.hold(&[Key::Restore], 2);
    }
    basic.wait_until_ready();
    assert!(basic.screen().contains(&" 501".to_string()));
}

#[test]
fn machine_code_can_run_and_crash() {
    let mut basic = Basic::with(&["10 print \"still here\""]);
    // inc $D020, rts
    basic.line("poke 49152,238:poke 49153,32:poke 49154,208:poke 49155,96");
    let border = basic.c64.peek(0xD020);
    assert_eq!(basic.line("sys 49152:print \"back\""), says("BACK"));
    assert_ne!(basic.c64.peek(0xD020), border);

    basic.line("poke 49152,0");
    basic.type_line("sys 49152");
    basic.frames(30);
    basic.wait_until_ready();
    assert_eq!(basic.run(), says("STILL HERE"));
}

#[test]
fn says_that_there_are_no_drives() {
    let mut basic = Basic::with(&["10 print 1"]);
    let statements = [
        "save \"maze\"",
        "load \"maze\",8",
        "verify",
        "open 1,8,2,\"x\"",
        "close 1",
        "print#1,\"x\"",
        "cmd 1",
    ];
    for statement in statements {
        let answer = basic.line(statement).join("\n");
        assert!(answer.contains("AREN'T AVAILABLE"), "{statement}: {answer}");
        assert!(answer.ends_with("ERROR"), "{statement}: {answer}");
        assert_eq!(basic.line("print 5"), says(" 5"), "after {statement}");
    }
    assert_eq!(basic.line("list"), says(" 10 PRINT 1"));

    let mut basic = Basic::with(&["10 input#1,a$"]);
    assert!(basic.run().join("\n").contains("AREN'T AVAILABLE"));
}

#[test]
fn has_a_clock() {
    let mut basic = Basic::with(&[
        "10 ti$=\"235958\"",
        "20 if ti$<>\"000001\" then 20",
        "30 print ti$;ti",
    ]);
    let start = basic.c64.cpu.cycles;
    // A sixtieth of a second can go by between reading TI$ and reading TI.
    let shown = basic.run();
    assert!(
        shown == says("000001 60") || shown == says("000001 61"),
        "{shown:?}"
    );
    let seconds = (basic.c64.cpu.cycles - start) as f64 / 985_248.0;
    assert!((2.0..6.0).contains(&seconds), "{seconds}");
}

#[test]
fn picks_numbers_at_random() {
    let mut basic = Basic::with(&[
        "10 for i=1 to 200:a=rnd(1):if a<0 or a>=1 then stop",
        "20 s=s+a:next:print s>80 and s<120",
    ]);
    assert_eq!(basic.run(), says("-1"));
    // The same seed gives the same numbers, and 0 asks for one from a timer.
    let seeded = basic.line("print rnd(-3);rnd(1)");
    assert_eq!(basic.line("print rnd(-3);rnd(1)"), seeded);
    assert_ne!(basic.line("print rnd(0)"), basic.line("print rnd(0)"));
}

/// `WAIT 6502,1` once wrote to a PET's screen, which is where BASIC is now.
#[test]
fn keeps_microsofts_joke_on_the_screen() {
    let mut basic = Basic::new();
    let before = basic.c64.ram.clone();
    basic.type_line("wait 6502,2");
    basic.wait_until_ready();
    assert!(basic.c64.text()[0].starts_with("MICROSOFT!MICROSOFT! "));

    // As many as fit, however many are asked for.
    for count in ["255", "0"] {
        basic.hold(&[Key::LeftShift, Key::Home], 2);
        basic.type_line(&format!("wait 6502,{count}"));
        basic.frames(30);
        let rows = basic.c64.text();
        assert!(rows[20].starts_with("MICROSOFT!MICROSOFT!"));
    }
    basic.hold(&[Key::LeftShift, Key::Home], 2);
    let start = basic.at("start") as usize;
    assert!(basic.c64.ram[start..0xA000] == before[start..0xA000]);
    assert_eq!(basic.c64.ram[0x07E8..0x0803], before[0x07E8..0x0803]);
    assert_eq!(basic.line("print 2+2"), says(" 4"));
}

#[test]
fn needs_its_roms() {
    // Without a KERNAL there is nothing to type at, but loading must not fail.
    C64::new(Roms::default())
        .load_program(MICROSOFT_BASIC.file)
        .unwrap();
}

/// Statements typed without a line number, and what each prints.
#[test]
fn evaluates() {
    let mut basic = Basic::new();
    let cases = [
        // Arithmetic, and what is worked out first.
        ("print 2+3*4^2", " 50"),
        ("print (2+3)*4;-2^2;7/2", " 20 -4  3.5"),
        ("print 1/3", " .333333333"),
        ("print 123456789*10;.001", " 1.23456789E+09  1E-03"),
        ("print 2^.5;1e38;-1e-30", " 1.41421356  1E+38 -1E-30"),
        ("print 1=1;1<>1;2>1;1>=2;\"a\"<\"b\"", "-1  0 -1  0 -1"),
        ("print 12 and 10;12 or 3;not 0", " 8  15 -1"),
        // Numbers and functions, to nine digits.
        (
            "print sqr(2);exp(1);log(10)",
            " 1.41421356  2.71828183  2.30258509",
        ),
        (
            "print sin(1);cos(1);tan(1)",
            " .841470985  .540302306  1.55740772",
        ),
        ("print atn(1);atn(.5)", " .785398163  .463647609"),
        ("print int(-2.5);abs(-3);sgn(-9);sgn(0)", "-3  3 -1  0"),
        // Text.
        ("print \"cat\"+\"nap\"", "CATNAP"),
        ("print left$(\"turnip\",3);right$(\"turnip\",3)", "TURNIP"),
        ("print mid$(\"turnip\",2,3);len(\"turnip\")", "URN 6"),
        ("print asc(\"a\");chr$(66);val(\"12.5x\")", " 65 B 12.5"),
        ("print str$(42)+\"!\"", " 42!"),
        // Variables: numbers, whole numbers, text and lists.
        ("a=5:a%=7.9:a$=\"x\":print a;a%;a$", " 5  7 X"),
        ("dim b(3,2):b(3,2)=9:print b(3,2);b(0,0)", " 9  0"),
        ("c$(2)=\"two\":print c$(2)", "TWO"),
        // Where things are printed.
        ("print 1,2", " 1         2"),
        ("print \"a\";tab(5);\"b\";spc(2);\"c\"", "A    B  C"),
        ("print \"abc\";pos(0)", "ABC 3"),
        ("poke 49152,99:print peek(49152)", " 99"),
        ("for i=1 to 3:print i;:next", " 1  2  3"),
        ("for i=3 to 1 step -1:print i;:next", " 3  2  1"),
        ("if 2>1 then print \"yes\"", "YES"),
        ("wait 1,1:print \"waited\"", "WAITED"),
    ];
    for (statement, answer) in cases {
        let rows = basic.line(statement).join("\n");
        assert_eq!(rows.trim_end(), answer, "{statement}");
        basic.line("clr");
    }
}

/// Whole programs, and what each prints.
#[test]
fn runs_programs() {
    let cases: [(&[&str], &str); 8] = [
        (
            &[
                "10 gosub 40",
                "20 print \"back\"",
                "30 end",
                "40 print \"there\"",
                "50 return",
            ],
            "THERE\nBACK",
        ),
        (
            &[
                "10 for i=1 to 3",
                "20 on i goto 40,50",
                "30 print \"on\":goto 60",
                "40 print \"one\":goto 60",
                "50 print \"two\"",
                "60 next",
            ],
            "ONE\nTWO\nON",
        ),
        (
            &[
                "10 for i=1 to 2:on i gosub 30,40:next",
                "20 end",
                "30 print \"a\":return",
                "40 print \"b\":return",
            ],
            "A\nB",
        ),
        (
            &[
                "10 read a,b$:print a;b$",
                "20 restore:read c:print c",
                "30 data 7,turnip",
            ],
            " 7 TURNIP\n 7",
        ),
        (&["10 def fn s(x)=x*x", "20 print fn s(7)"], " 49"),
        (
            &["10 rem print 1", "20 let a=2:print a:end", "30 print 3"],
            " 2",
        ),
        (
            &[
                "10 for i=1 to 2:for j=1 to 2",
                "20 print i*10+j;",
                "30 next j,i",
            ],
            " 11  12  21  22",
        ),
        (
            &[
                "10 a=1:clr:print a",
                "20 run 40",
                "30 print \"no\"",
                "40 print \"ran\"",
            ],
            " 0\nRAN",
        ),
    ];
    for (program, printed) in cases {
        let rows = Basic::with(program).run().join("\n");
        assert_eq!(rows.trim_end(), printed, "{program:?}");
    }
}

#[test]
fn asks_for_input() {
    let mut basic = Basic::with(&[
        "10 input \"how many\";n",
        "20 print n*2",
        "30 input a$,b$:print b$;a$",
    ]);
    basic.type_line(CLEAR);
    basic.wait_until_ready();
    basic.type_line("run");
    basic.frames(10);
    basic.type_line("lots");
    basic.frames(10);
    basic.type_line("21");
    basic.frames(10);
    basic.type_line("nip,tur");
    basic.wait_until_ready();
    let rows = basic.screen().join("\n");
    for part in [
        "HOW MANY? LOTS",
        "?REDO FROM START",
        "HOW MANY? 21\n 42",
        "? NIP,TUR\nTURNIP",
    ] {
        assert!(rows.contains(part), "{part} isn't in:\n{rows}");
    }
}

#[test]
fn an_empty_answer_stops_and_cont_asks_again() {
    let mut basic = Basic::with(&["10 input a", "20 print a*2"]);
    basic.type_line("run");
    basic.frames(10);
    basic.type_line("");
    basic.wait_until_ready();
    basic.type_line("cont");
    basic.frames(10);
    basic.type_line("4");
    basic.wait_until_ready();
    assert!(basic.screen().contains(&" 8".to_string()));
}

#[test]
fn reads_single_keys() {
    let mut basic = Basic::with(&["10 get a$:if a$=\"\" then 10", "20 print \"got \";a$"]);
    basic.type_line("run");
    basic.frames(20);
    basic.type_text("q");
    basic.wait_until_ready();
    assert!(basic.screen().contains(&"GOT Q".to_string()));
}

#[test]
fn explains_mistakes() {
    let mut basic = Basic::new();
    let cases = [
        ("prnt 1", "?SYNTAX ERROR"),
        ("next", "?NEXT WITHOUT FOR ERROR"),
        ("return", "?RETURN WITHOUT GOSUB ERROR"),
        ("read a", "?OUT OF DATA ERROR"),
        ("poke 1,256", "?ILLEGAL QUANTITY ERROR"),
        ("print 1e38*10", "?OVERFLOW ERROR"),
        ("dim a(9999)", "?OUT OF MEMORY ERROR"),
        ("goto 99", "?UNDEF'D STATEMENT ERROR"),
        ("a(11)=1", "?BAD SUBSCRIPT ERROR"),
        ("dim c(1),c(1)", "?REDIM'D ARRAY ERROR"),
        ("print 1/0", "?DIVISION BY ZERO ERROR"),
        ("input a", "?ILLEGAL DIRECT ERROR"),
        ("a=\"x\"", "?TYPE MISMATCH ERROR"),
        ("print fn z(1)", "?UNDEF'D FUNCTION ERROR"),
        ("cont", "?CAN'T CONTINUE ERROR"),
        ("print usr(1)", "?ILLEGAL QUANTITY ERROR"),
        (
            "print \"a\"+(\"b\"+(\"c\"+(\"d\"+\"e\")))",
            "?FORMULA TOO COMPLEX ERROR",
        ),
    ];
    for (statement, message) in cases {
        let rows = basic.line(statement);
        assert_eq!(
            rows.last().map(String::as_str),
            Some(message),
            "{statement}"
        );
    }
    let mut basic = Basic::with(&["10 print 1", "20 print 1/0"]);
    let rows = basic.run();
    assert_eq!(
        rows.last().map(|row| row.trim_end().replace("  ", " ")),
        Some("?DIVISION BY ZERO ERROR IN 20".into())
    );

    let mut basic = Basic::with(&["10 a$=a$+\"0123456789\":goto 10"]);
    assert!(basic
        .run()
        .last()
        .unwrap()
        .starts_with("?STRING TOO LONG ERROR IN"));
}

#[test]
fn survives_running_out_of_memory() {
    let mut basic = Basic::with(&["10 dim a(5000)", "20 dim b(5000)"]);
    assert!(basic
        .run()
        .last()
        .unwrap()
        .starts_with("?OUT OF MEMORY ERROR IN"));
    assert_eq!(basic.line("list").len(), 2);
    assert_eq!(basic.line("clr:print 6*7"), says(" 42"));

    let mut basic = Basic::with(&["10 gosub 10"]);
    assert!(basic
        .run()
        .last()
        .unwrap()
        .starts_with("?OUT OF MEMORY ERROR IN"));
}

/// Every new piece of text uses fresh memory, until BASIC has to stop and gather
/// up what is no longer wanted.
#[test]
fn reclaims_memory_from_text() {
    let mut basic = Basic::with(&[
        "10 dim k$(20):for i=0 to 20:k$(i)=\"keep\"+str$(i):next",
        "20 for i=1 to 900",
        "30 a$=\"\":for j=1 to 6:a$=a$+\"0123456789\":next",
        "40 next",
        "50 for i=0 to 20:if k$(i)<>\"keep\"+str$(i) then stop",
        "60 next:print a$;len(a$)",
    ]);
    let rows = basic.run().concat();
    assert_eq!(rows.trim_end(), "0123456789".repeat(6) + " 60");
}

#[test]
fn edits_lines() {
    let mut basic = Basic::with(&["30 print 3", "10 print 1", "20 print 2"]);
    assert_eq!(
        basic.line("list"),
        says(" 10 PRINT 1\n 20 PRINT 2\n 30 PRINT 3")
    );
    basic.type_line("20");
    basic.type_line("10 print 9");
    assert_eq!(basic.line("list"), says(" 10 PRINT 9\n 30 PRINT 3"));
    assert_eq!(basic.line("list 30"), says(" 30 PRINT 3"));
    assert_eq!(basic.line("list -10"), says(" 10 PRINT 9"));

    // Move up to a line on the screen, change it, and press RETURN.
    basic.line("list 30");
    let rows = basic.c64.text();
    let line = rows.iter().position(|row| row.starts_with(" 30")).unwrap();
    let cursor = basic.c64.ram[0xD6] as usize;
    for _ in line..cursor {
        basic.hold(&[Key::LeftShift, Key::CursorDown], 2);
    }
    for _ in 0..10 {
        basic.hold(&[Key::CursorRight], 2);
    }
    basic.type_line("7");
    assert_eq!(basic.line("list"), says(" 10 PRINT 9\n 30 PRINT 7"));
}

/// Pi is a character of its own on a Commodore, and BASIC knows its value.
#[test]
fn knows_pi() {
    let mut basic = Basic::new();
    basic.type_line(CLEAR);
    basic.wait_until_ready();
    basic.type_text("10 print ");
    basic.hold(&[Key::LeftShift, Key::UpArrow], 2);
    basic.type_line("*2");
    let typed = basic.screen().pop().unwrap();
    assert_eq!(basic.run(), says(" 6.28318531"));
    // It lists as the same character, too.
    assert_eq!(basic.line("list")[0].trim(), typed.trim());

    // Comments and text keep it as well.
    basic.line("new");
    basic.type_text("10 rem ");
    basic.hold(&[Key::LeftShift, Key::UpArrow], 2);
    basic.type_line("\"");
    let typed = basic.screen().pop().unwrap();
    assert_eq!(basic.line("list")[0].trim(), typed.trim());
}

/// BASIC is in ordinary memory here, so a mistake could damage it.
#[test]
fn never_changes_its_own_code() {
    let mut basic = Basic::new();
    let code = basic.at("start") as usize..0xA000;
    let before = basic.c64.ram[code.clone()].to_vec();
    for line in [
        "10 dim a(900):for i=0 to 900:a(i)=i:next",
        "20 for i=1 to 800:a$=a$+\"x\":if len(a$)>200 then a$=\"\"",
        "30 next:print sin(2)^3;rnd(0);ti$",
        "40 dim b(9000)",
    ] {
        basic.type_line(line);
        basic.frames(4);
    }
    basic.run();
    basic.line("print a$(1),usr(0)");
    basic.line("list");
    assert!(basic.c64.ram[code] == before[..]);
}

#[test]
fn stop_and_go_to() {
    let mut basic = Basic::with(&["10 print 1:go to 30", "20 print 2", "30 stop", "40 print 4"]);
    assert_eq!(basic.run()[0], " 1");
    let rows = basic.line("cont");
    assert_eq!(rows, says(" 4"));
}

/// `USR` hands a number to machine code, whose address goes in 785 and 786.
#[test]
fn calls_machine_code_with_a_number() {
    let mut basic = Basic::new();
    // Doubles the number, by adding one to its power of two: inc $61, rts
    basic.line("poke 49152,230:poke 49153,97:poke 49154,96");
    basic.line("poke 785,0:poke 786,192");
    assert_eq!(basic.line("print usr(21)"), says(" 42"));
}

/// The programs in the guide do something, without mistakes.
#[test]
fn the_guides_programs_run() {
    let guide = include_str!("../../../docs/basic.md").replace('\r', "");
    let programs: Vec<_> = guide.split("```basic\n").skip(1).collect();
    assert!(programs.len() >= 5);
    for program in programs {
        let program = program.split("```").next().unwrap();
        let lines: Vec<_> = program.lines().collect();
        let mut basic = Basic::with(&lines);
        basic.type_line(CLEAR);
        basic.wait_until_ready();
        basic.type_line("run");
        if program.contains("INPUT") {
            for guess in 1..=100 {
                basic.frames(12);
                if basic.screen().iter().any(|row| row == "THAT'S IT!") {
                    break;
                }
                basic.type_line(&guess.to_string());
            }
        }
        basic.wait_until_ready();
        let screen = basic.screen().join("\n");
        assert!(!screen.contains("ERROR"), "{lines:?}\n{screen}");
        assert!(
            basic.screen().len() > 3 || program.contains("POKE"),
            "{screen}"
        );
    }
}

/// The scale in the guide plays the eight notes it lists.
#[test]
fn the_guides_scale_is_in_tune() {
    let guide = include_str!("../../../docs/basic.md").replace('\r', "");
    let mut programs = guide.split("```basic\n").skip(1);
    let scale = programs.find(|it| it.contains("DATA 262")).unwrap();
    let lines: Vec<_> = scale.split("```").next().unwrap().lines().collect();
    let mut basic = Basic::with(&lines);
    basic.type_line("run");
    let mut played = Vec::new();
    for _ in 0..400 {
        basic.frames(1);
        let sid = &basic.c64.sid;
        let pitch = u16::from_le_bytes([sid.registers[0], sid.registers[1]]);
        let hertz = pitch as f64 * 985_248.0 / 16_777_216.0;
        if sid.voices[0].envelope.level > 200 && played.last() != Some(&hertz) {
            played.push(hertz);
        }
    }
    let scale = [262.0, 294.0, 330.0, 349.0, 392.0, 440.0, 494.0, 523.0];
    assert_eq!(played.len(), scale.len(), "{played:?}");
    for (hertz, wanted) in played.iter().zip(scale) {
        // A twelfth of the way to the next key on a piano.
        assert!((hertz / wanted - 1.0).abs() < 0.005, "{played:?}");
    }
}
