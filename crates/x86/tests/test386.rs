//! [test386.asm](https://github.com/barotto/test386.asm): a program that takes the place of a PC's
//! BIOS and tests the processor, protected mode most of all. It was made for emulators, by others
//! than us, so it finds what we both forgot and what we misread. It is under the GPL, so
//! `scripts/fetch-test-suites.sh` downloads and builds it, and no part of it is here.

use std::collections::VecDeque;
use std::path::PathBuf;

use emu6502_x86::{Bus, Cpu, Instruction, Stop, Tick};

/// It puts the number of each test here before it begins.
const PROGRESS: u16 = 0x190;
/// The build script has it print here.
const PRINTER: u16 = 0xE9;
/// The test of virtual 8086 mode, and the one after it.
const VIRTUAL_MODE: u8 = 0x21;
const AFTER_VIRTUAL_MODE: u8 = 0x0B;
/// How many instructions it may take, which is far more than it needs.
const LONGEST: u64 = 100_000_000;
/// What it says when all is done.
const DONE: u8 = 0xFF;

struct Computer {
    memory: Vec<u8>,
    tests: Vec<u8>,
    printed: Vec<u8>,
}

impl Computer {
    /// The program is at the end of the first megabyte, and again at the end of all memory.
    fn place(address: u32) -> usize {
        if address >= 0xFFFF_0000 {
            (address & 0xF_FFFF) as usize
        } else {
            address as usize
        }
    }
}

impl Bus for Computer {
    fn read(&mut self, address: u32) -> u8 {
        self.memory
            .get(Self::place(address))
            .copied()
            .unwrap_or(0xFF)
    }

    fn write(&mut self, address: u32, value: u8) {
        if address < 0xF_0000 {
            self.memory[address as usize] = value;
        }
    }

    fn output(&mut self, port: u16, value: u8) {
        match port {
            PROGRESS => self.tests.push(value),
            PRINTER => self.printed.push(value),
            _ => {}
        }
    }
}

/// Run it to its end, and give what it printed.
fn run() -> (Vec<u8>, PathBuf) {
    let suites = std::env::var_os("EMU6502_TEST_SUITES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/test-suites"),
        PathBuf::from,
    );
    let folder = suites.join("test386");
    let program = std::fs::read(folder.join("test386.bin"))
        .expect("run scripts/fetch-test-suites.sh to get this test");
    let mut computer = Computer {
        memory: vec![0; 0x10_0000],
        tests: Vec::new(),
        printed: Vec::new(),
    };
    computer.memory[0xF_0000..].copy_from_slice(&program);

    let mut cpu = Cpu::new();
    cpu.jump_to(0xF000, 0xFFF0);
    let mut before_virtual_mode = None;
    let mut last = VecDeque::new();
    loop {
        let line = cpu.next_instruction(|at| {
            let at = Computer::place(at);
            computer.memory.get(at).copied().unwrap_or(0xFF)
        });
        // A failed check jumps to itself, or halts.
        let is_stuck = last.back() == Some(&(cpu.cs(), line)) && line.repeat.is_none();
        if last.len() == 12 {
            last.pop_front();
        }
        last.push_back((cpu.cs(), line));

        let done = cpu.tick(&mut computer);
        let test = computer.tests.last().copied().unwrap_or(0);
        if test == DONE {
            return (computer.printed, folder);
        }
        if test == VIRTUAL_MODE && before_virtual_mode.is_none() {
            before_virtual_mode = Some(cpu.clone());
        }
        match done {
            // That mode isn't emulated, so go on with the next test as if this one had passed.
            Tick::Stopped(Stop::Virtual) => {
                cpu = before_virtual_mode
                    .take()
                    .expect("nothing else uses virtual 8086 mode");
                // MOV AL,number, and then what it does to say so
                let next = [0xB0, AFTER_VIRTUAL_MODE, 0x66, 0xBA, 0x90, 0x01, 0xEE];
                let at = program.windows(next.len()).position(|code| code == next);
                cpu.ip = at.expect("the next test") as u32;
            }
            Tick::Stopped(_) => fail(&cpu, &computer, test, &last),
            _ if cpu.halted || is_stuck || cpu.instructions > LONGEST => {
                fail(&cpu, &computer, test, &last)
            }
            _ => {}
        }
    }
}

fn fail(cpu: &Cpu, computer: &Computer, test: u8, last: &VecDeque<(u16, Instruction)>) -> ! {
    for (segment, line) in last {
        println!("{segment:04X}:{:08X}  {line}", line.address);
    }
    println!("{:08X?} {:08X?}", cpu.registers, cpu.control);
    println!("flags {:X}, ring {}", cpu.flags.to_bits(), cpu.ring());
    println!("{} characters printed", computer.printed.len());
    panic!("test {test:02X} failed");
}

#[test]
#[ignore = "needs scripts/fetch-test-suites.sh"]
fn every_test_passes_and_prints_what_it_should() {
    let (printed, folder) = run();
    let expected = std::fs::read(folder.join("test386-EE-reference.txt")).unwrap();
    let (printed, expected) = (
        String::from_utf8_lossy(&printed),
        String::from_utf8_lossy(&expected),
    );
    for (number, (ours, theirs)) in printed.lines().zip(expected.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", number + 1);
    }
    assert_eq!(printed.lines().count(), expected.lines().count());
}
