//! Protected mode, by the rules in Intel's 80386 Programmer's Reference Manual. The recordings
//! from a real chip have none of it, so each rule has a program here that keeps or breaks it.

use emu6502_x86::{Bus, Cpu, Descriptor, Fault, Flags, Instruction, Size, Stop, Tick};

const SEGMENTS: u32 = 0x1000;
const LOCAL: u32 = 0x2000;
const TASK: u32 = 0x3000;
const INTERRUPTS: u32 = 0x4000;
/// Where interrupt 0's routine is. The others follow, 16 bytes apart.
const ROUTINES: u32 = 0x8000;
const CODE: u32 = 0x1_0000;
const INNER_STACK: u32 = 0x9_0000;
const OUTER_STACK: u32 = 0x8_0000;

// The selectors. Most segments start at 0 and reach 4 GB.
const CODE_0: u16 = 0x08;
const DATA_0: u16 = 0x10;
const CODE_3: u16 = 0x18 | 3;
const DATA_3: u16 = 0x20 | 3;
const CODE_16: u16 = 0x28;
/// 100h bytes, from 20000h on.
const SMALL: u16 = 0x30;
const READ_ONLY: u16 = 0x38;
/// Code that can't be read.
const RUN_ONLY: u16 = 0x40;
/// Code of ring 0 that any ring may run, in its own.
const CONFORMING: u16 = 0x48;
const MISSING_DATA: u16 = 0x50;
const MISSING_CODE: u16 = 0x58;
/// From 1000h on, and not below.
const DOWNWARDS: u16 = 0x60;
const THE_TASK: u16 = 0x68;
const THE_LOCAL_TABLE: u16 = 0x70;
/// To `CODE_0:9000`, for any ring, with two numbers to copy.
const GATE: u16 = 0x78 | 3;
/// The same, for ring 0 only.
const INNER_GATE: u16 = 0x80;
const TASK_GATE: u16 = 0x88 | 3;
const STACK_16: u16 = 0x90;
const DATA_1: u16 = 0x98 | 1;
const OTHER_TASK: u16 = 0xA0;
/// To `CODE_16:9000`, with 16 bits.
const GATE_16: u16 = 0xA8 | 3;
/// A stack for ring 3 that isn't there.
const MISSING_STACK: u16 = 0xB0 | 3;
/// The first in the other table: as `SMALL`, for any ring.
const IN_LOCAL: u16 = 0x04;
const PAST_THE_END: u16 = 0x0FF8;

fn entry(base: u32, limit: u32, rights: u32) -> [u32; 2] {
    let high = base & 0xFF00_0000 | limit & 0xF_0000 | base >> 16 & 0xFF;
    [base << 16 | limit & 0xFFFF, high | (rights & 0xF0FF) << 8]
}

fn gate(selector: u16, offset: u32, rights: u32) -> [u32; 2] {
    [
        (selector as u32) << 16 | offset & 0xFFFF,
        offset & 0xFFFF_0000 | rights,
    ]
}

/// A processor in protected mode, and its memory.
struct Machine {
    cpu: Cpu,
    memory: Vec<u8>,
}

impl Machine {
    /// Start in real mode, set up the tables, and go to protected mode as a program would.
    fn new() -> Self {
        let mut memory = vec![0; 0x40_0000];
        let mut put = |at: u32, entry: [u32; 2]| {
            memory.write_dword(at, entry[0]);
            memory.write_dword(at + 4, entry[1]);
        };
        for (selector, entry) in [
            (CODE_0, entry(0, 0xF_FFFF, 0xC09A)),
            (DATA_0, entry(0, 0xF_FFFF, 0xC092)),
            (CODE_3, entry(0, 0xF_FFFF, 0xC0FA)),
            (DATA_3, entry(0, 0xF_FFFF, 0xC0F2)),
            (CODE_16, entry(0, 0xFFFF, 0x009A)),
            (SMALL, entry(0x2_0000, 0xFF, 0x0092)),
            (READ_ONLY, entry(0, 0xF_FFFF, 0xC090)),
            (RUN_ONLY, entry(0, 0xF_FFFF, 0xC098)),
            (CONFORMING, entry(0, 0xF_FFFF, 0xC09E)),
            (MISSING_DATA, entry(0, 0xF_FFFF, 0xC012)),
            (MISSING_CODE, entry(0, 0xF_FFFF, 0xC01A)),
            (DOWNWARDS, entry(0, 0, 0xC096)),
            (THE_TASK, entry(TASK, 0x87, 0x0089)),
            (THE_LOCAL_TABLE, entry(LOCAL, 7, 0x0082)),
            (GATE, gate(CODE_0, 0x9000, 0xEC02)),
            (INNER_GATE, gate(CODE_0, 0x9000, 0x8C00)),
            (TASK_GATE, gate(OTHER_TASK, 0, 0xE500)),
            (STACK_16, entry(0, 0xFFFF, 0x0092)),
            (DATA_1, entry(0, 0xF_FFFF, 0xC0B2)),
            (OTHER_TASK, entry(0x3800, 0x67, 0x0089)),
            (GATE_16, gate(CODE_16, 0x9000, 0xE400)),
            (MISSING_STACK, entry(0, 0xF_FFFF, 0xC072)),
        ] {
            put(SEGMENTS + (selector & !7) as u32, entry);
        }
        put(LOCAL, entry(0x2_0000, 0xFF, 0x00F2));
        for vector in 0..0x40 {
            put(
                INTERRUPTS + vector * 8,
                gate(CODE_0, ROUTINES + vector * 16, 0x8E00),
            );
        }
        for (vector, entry) in [
            (0x40, gate(CODE_0, 0x8400, 0xEF00)), // any ring, and interrupts stay on
            (0x41, gate(CODE_16, 0x8410, 0xE600)), // 16 bits
            (0x42, gate(OTHER_TASK, 0, 0xE500)),
            (0x43, gate(CODE_0, 0x8430, 0x6E00)),     // missing
            (0x44, gate(DATA_0, 0x8440, 0xEE00)),     // not code
            (0x45, gate(0, 0x8450, 0xEE00)),          // nowhere
            (0x46, gate(CONFORMING, 0x8460, 0xEE00)), // stays in its ring
            (0x47, gate(MISSING_CODE, 0x8470, 0xEE00)), // to what isn't there
            (0x48, gate(CODE_16, 0x1_0000, 0xEE00)),  // past the end
        ] {
            put(INTERRUPTS + vector * 8, entry);
        }
        memory.write_dword(TASK + 4, INNER_STACK);
        memory.write_dword(TASK + 8, DATA_0 as u32);
        // Ring 3 may use ports 0 to FF but for 21 and 43.
        memory.write_word(TASK + 102, 0x68);
        memory[TASK as usize + 0x68 + 4] = 1 << 1;
        memory[TASK as usize + 0x68 + 8] = 1 << 3;

        let code = [
            0x0F, 0x01, 0x16, 0x00, 0x06, // LGDT [0600]
            0x0F, 0x01, 0x1E, 0x06, 0x06, // LIDT [0606]
            0x0F, 0x20, 0xC0, 0x40, 0x0F, 0x22, 0xC0, // MOV EAX,CR0, INC AX, MOV CR0,EAX
            0x66, 0xEA, 0x00, 0x00, 0x01, 0x00, 0x08, 0x00, // JMP FAR 0008:00010000
        ];
        memory[0x500..0x500 + code.len()].copy_from_slice(&code);
        memory[0x600..0x606].copy_from_slice(&[0xB7, 0, 0x00, 0x10, 0, 0]);
        memory[0x606..0x60C].copy_from_slice(&[0x47, 2, 0x00, 0x40, 0, 0]);
        let mut cpu = Cpu::new();
        cpu.jump_to(0, 0x500);
        for _ in 0..6 {
            assert_eq!(cpu.tick(&mut memory), Tick::Done);
        }
        assert!(cpu.is_protected());
        assert_eq!((cpu.cs(), cpu.ip), (CODE_0, CODE));
        for (register, selector) in [(2, DATA_0), (3, DATA_0), (0, DATA_0)] {
            cpu.load_segment(&mut memory, register, selector).unwrap();
        }
        cpu.registers[4] = INNER_STACK;
        let mut machine = Self { cpu, memory };
        machine.run(&[
            0x66, 0xB8, 0x68, 0x00, 0x0F, 0x00, 0xD8, // MOV AX,0068, LTR AX
            0x66, 0xB8, 0x70, 0x00, 0x0F, 0x00, 0xD0, // MOV AX,0070, LLDT AX
        ]);
        machine.cpu.registers[0] = 0;
        machine
    }

    /// The same in ring 3, which is entered by returning to it.
    fn in_ring_3() -> Self {
        let mut machine = Self::new();
        machine.return_to(CODE_3, 0x2, DATA_3);
        assert_eq!(machine.tick(), Tick::Done);
        assert_eq!(machine.cpu.ring(), 3);
        for register in [0, 3] {
            let Self { cpu, memory } = &mut machine;
            cpu.load_segment(memory, register, DATA_3).unwrap();
        }
        machine
    }

    fn in_ring(ring: u8) -> Self {
        if ring == 3 {
            Self::in_ring_3()
        } else {
            Self::new()
        }
    }

    /// Have an `IRETD` come next that returns to `CODE` in this segment.
    fn return_to(&mut self, code: u16, flags: u32, stack: u16) {
        for value in [stack as u32, OUTER_STACK, flags, code as u32, CODE] {
            self.push(value);
        }
        self.put(&[0xCF]);
    }

    fn push(&mut self, value: u32) {
        self.cpu.registers[4] -= 4;
        self.memory.write_dword(self.cpu.registers[4], value);
    }

    /// What is on the stack, the top first.
    fn stack<const N: usize>(&mut self) -> [u32; N] {
        core::array::from_fn(|index| {
            let at = self.cpu.stack_at(index as u32 * 4);
            self.memory.read_dword(self.cpu.segments[2].base + at)
        })
    }

    /// Put code where it runs next.
    fn put(&mut self, code: &[u8]) {
        self.cpu.ip = CODE;
        self.memory[CODE as usize..CODE as usize + code.len()].copy_from_slice(code);
    }

    fn tick(&mut self) -> Tick {
        self.cpu.tick(&mut self.memory)
    }

    /// Run some code to its end, without a fault.
    fn run(&mut self, code: &[u8]) {
        self.put(code);
        while self.cpu.ip != CODE + code.len() as u32 {
            assert!(matches!(self.tick(), Tick::Done | Tick::Repeats));
        }
    }

    /// Run some code until something interrupts it.
    fn run_to_interrupt(&mut self, code: &[u8]) -> u8 {
        self.put(code);
        for _ in 0..100 {
            match self.tick() {
                Tick::Interrupted(vector) => return vector,
                Tick::Done | Tick::Repeats => {}
                other => panic!("{other:?} at {:X}", self.cpu.ip),
            }
        }
        panic!("nothing interrupted it")
    }

    /// Change the rights in an entry.
    fn change(&mut self, selector: u16, change: impl Fn(u32) -> u32) {
        let at = SEGMENTS + (selector & !7) as u32 + 4;
        let high = self.memory.read_dword(at);
        self.memory.write_dword(at, change(high));
    }
}

#[test]
fn memory_above_1_mb_is_in_reach() {
    let mut machine = Machine::new();
    // MOV DWORD [200000],12345678
    machine.run(&[0xC7, 0x05, 0x00, 0x00, 0x20, 0x00, 0x78, 0x56, 0x34, 0x12]);
    assert_eq!(machine.memory.read_dword(0x20_0000), 0x1234_5678);
}

#[test]
fn the_same_bytes_are_one_instruction_in_a_32_bit_segment_and_two_in_another() {
    let bytes = [0xB8, 0x78, 0x56, 0x34, 0x12];
    let mut machine = Machine::new();
    machine.put(&bytes);
    machine.tick();
    assert_eq!(machine.cpu.registers[0], 0x1234_5678);
    assert_eq!(machine.cpu.ip, CODE + 5);

    let peek = |offset: u32| bytes[offset as usize % 5];
    let text = |size| Instruction::read(0, size, peek).to_string();
    assert_eq!(text(Size::Dword), "MOV EAX,12345678");
    assert_eq!(text(Size::Word), "MOV AX,5678");
}

#[test]
fn a_segment_shows_what_the_table_says() {
    let mut machine = Machine::new();
    let Machine { cpu, memory } = &mut machine;
    cpu.load_segment(memory, 4, SMALL).unwrap();
    let small = cpu.segments[4];
    assert_eq!(
        (small.selector, small.base, small.limit),
        (SMALL, 0x2_0000, 0xFF)
    );
    assert!(small.rights.is_writable() && !small.rights.is_code() && !small.rights.is_wide());
    let code = cpu.segments[1];
    assert_eq!((code.base, code.limit), (0, 0xFFFF_FFFF));
    assert!(code.rights.is_code() && code.rights.is_wide() && code.rights.is_readable());
    assert_eq!(cpu.code_size(), Size::Dword);
    // It was used, and the table says so now.
    assert_eq!(memory[SEGMENTS as usize + SMALL as usize + 5], 0x93);
    // What is in the register stays when the table changes.
    memory.write_dword(SEGMENTS + SMALL as u32, 0);
    assert_eq!(cpu.segments[4], small);
}

#[test]
fn a_selector_can_come_from_the_programs_own_table() {
    let mut machine = Machine::new();
    machine.memory[0x2_0010] = 0x5A;
    machine.run(&[
        0x66, 0xB8, 0x04, 0x00, 0x8E, 0xE0, // MOV AX,0004, MOV FS,AX
        0x64, 0xA0, 0x10, 0, 0, 0, // MOV AL,FS:[10]
    ]);
    assert_eq!(machine.cpu.segments[4].selector, IN_LOCAL);
    assert_eq!(machine.cpu.al(), 0x5A);
}

#[test]
fn a_program_can_go_back_to_real_mode() {
    let mut machine = Machine::new();
    let code = [
        0xB8, 0x90, 0, 0, 0, 0x8E, 0xD0, 0x8E, 0xD8, // a stack and data of 64 KB
        0xEA, 0x00, 0x07, 0, 0, 0x28, 0, // JMP FAR 0028:00000700
    ];
    let back = [
        0x0F, 0x20, 0xC0, 0x48, 0x0F, 0x22, 0xC0, // MOV EAX,CR0, DEC AX, MOV CR0,EAX
        0xEA, 0x10, 0x07, 0x00, 0x00, // JMP FAR 0000:0710
    ];
    machine.memory[0x700..0x700 + back.len()].copy_from_slice(&back);
    // MOV AX,1234, MOV DS,AX, MOV [0002],AX
    let real = [0xB8, 0x34, 0x12, 0x8E, 0xD8, 0xA3, 0x02, 0x00];
    machine.memory[0x710..0x710 + real.len()].copy_from_slice(&real);
    machine.put(&code);
    for _ in 0..11 {
        assert_eq!(machine.tick(), Tick::Done, "at {:X}", machine.cpu.ip);
    }
    assert!(!machine.cpu.is_protected());
    assert_eq!(machine.cpu.code_size(), Size::Word);
    assert_eq!((machine.cpu.cs(), machine.cpu.ip), (0, 0x718));
    assert_eq!(machine.memory.read_word(0x1_2342), 0x1234);
}

/// Each breaks one rule. The code is for 32 bits, and starts with EAX as 0.
#[test]
fn every_rule_has_its_error() {
    // MOV AX,selector, then MOV to a segment register.
    let load = |register: u8, selector: u16| {
        let [low, high] = selector.to_le_bytes();
        vec![0x66, 0xB8, low, high, 0x8E, 0xC0 | register << 3]
    };
    let with = |mut first: Vec<u8>, then: &[u8]| {
        first.extend_from_slice(then);
        first
    };
    let far = |opcode: u8, selector: u16, offset: u32| {
        let mut code = vec![opcode];
        code.extend_from_slice(&offset.to_le_bytes());
        code.extend_from_slice(&selector.to_le_bytes());
        code
    };
    let system = |register: u8, selector: u16| {
        let [low, high] = selector.to_le_bytes();
        vec![0x66, 0xB8, low, high, 0x0F, 0x00, 0xC0 | register << 3]
    };
    const ES: u8 = 0;
    const SS: u8 = 2;
    const DS: u8 = 3;
    const FS: u8 = 4;
    const JUMP: u8 = 0xEA;
    const CALL: u8 = 0x9A;
    let bare = |selector: u16| selector & !3;
    let general = Fault::General;
    // MOV AL,FS:[100] and MOV AL,FS:[0]
    let read_100: &[u8] = &[0x64, 0xA0, 0, 1, 0, 0];
    let read_0: &[u8] = &[0x64, 0xA0, 0, 0, 0, 0];
    let write_0: &[u8] = &[0x64, 0xA2, 0, 0, 0, 0];

    let rules: Vec<(&str, u8, Vec<u8>, Fault)> = vec![
        // Loading a segment register.
        ("past the table", 0, load(DS, PAST_THE_END), general(0xFF8)),
        ("past the local table", 0, load(DS, 0x0C), general(0x0C)),
        ("an inner segment", 3, load(DS, DATA_0), general(DATA_0)),
        (
            "an inner segment, asked for as ring 1",
            3,
            load(ES, DATA_1),
            general(bare(DATA_1)),
        ),
        (
            "a ring's own, asked for as an outer one",
            0,
            load(DS, DATA_0 | 3),
            general(DATA_0),
        ),
        (
            "code that can't be read",
            0,
            load(DS, RUN_ONLY),
            general(RUN_ONLY),
        ),
        (
            "a task as data",
            0,
            load(DS, OTHER_TASK),
            general(OTHER_TASK),
        ),
        (
            "missing data",
            0,
            load(DS, MISSING_DATA),
            Fault::NotPresent(MISSING_DATA),
        ),
        ("no stack", 0, load(SS, 0), general(0)),
        (
            "a stack of another ring",
            0,
            load(SS, DATA_3),
            general(0x20),
        ),
        ("a stack in code", 0, load(SS, CODE_0), general(CODE_0)),
        (
            "a stack that can't be written",
            0,
            load(SS, READ_ONLY),
            general(READ_ONLY),
        ),
        (
            "a missing stack",
            0,
            load(SS, MISSING_DATA),
            Fault::Stack(MISSING_DATA),
        ),
        // Using one.
        ("no segment", 0, with(load(FS, 0), read_0), general(0)),
        (
            "past the end",
            0,
            with(load(FS, SMALL), read_100),
            general(0),
        ),
        (
            "partly past the end",
            0,
            with(load(FS, SMALL), &[0x64, 0xA1, 0xFD, 0, 0, 0]),
            general(0),
        ),
        (
            "writing what can only be read",
            0,
            with(load(FS, READ_ONLY), write_0),
            general(0),
        ),
        (
            "writing code",
            0,
            with(load(FS, CODE_0), write_0),
            general(0),
        ),
        (
            "below one that grows down",
            0,
            with(load(FS, DOWNWARDS), &[0x64, 0xA0, 0xFF, 0x0F, 0, 0]),
            general(0),
        ),
        (
            "past the end of the stack",
            0,
            with(load(SS, STACK_16), &[0x36, 0xA0, 0, 0, 1, 0]),
            Fault::Stack(0),
        ),
        // Going somewhere.
        ("a jump nowhere", 0, far(JUMP, 0, 0), general(0)),
        ("a jump to data", 0, far(JUMP, DATA_0, 0), general(DATA_0)),
        ("a jump inwards", 3, far(JUMP, CODE_0, 0), general(CODE_0)),
        ("a jump outwards", 0, far(JUMP, CODE_3, 0), general(0x18)),
        (
            "a jump to missing code",
            0,
            far(JUMP, MISSING_CODE, 0),
            Fault::NotPresent(MISSING_CODE),
        ),
        (
            "a jump past the end",
            0,
            far(JUMP, CODE_16, 0x1_0000),
            general(0),
        ),
        ("a call inwards", 3, far(CALL, CODE_0, 0), general(CODE_0)),
        (
            "a gate for an inner ring",
            3,
            far(CALL, INNER_GATE, 0),
            general(INNER_GATE),
        ),
        (
            "a jump inwards through a gate",
            3,
            far(JUMP, GATE, 0),
            general(CODE_0),
        ),
        // RETF with nothing, data, or an inner segment to return to.
        (
            "a return nowhere",
            0,
            vec![0x6A, 0, 0x6A, 0, 0xCB],
            general(0),
        ),
        (
            "a return to data",
            0,
            vec![0x6A, 0x10, 0x6A, 0, 0xCB],
            general(DATA_0),
        ),
        (
            "a return inwards",
            3,
            vec![0x6A, 0x08, 0x6A, 0, 0xCB],
            general(CODE_0),
        ),
        (
            "a return outwards to an inner stack",
            0,
            vec![0x6A, 0x10, 0x6A, 0, 0x6A, 0x1B, 0x6A, 0, 0xCB],
            general(DATA_0),
        ),
        (
            "a return outwards to a missing stack",
            0,
            vec![0x68, 0xB3, 0, 0, 0, 0x6A, 0, 0x6A, 0x1B, 0x6A, 0, 0xCB],
            Fault::Stack(bare(MISSING_STACK)),
        ),
        // Interrupts that a program calls.
        ("an inner interrupt", 3, vec![0xCD, 0x10], general(0x82)),
        (
            "a missing interrupt",
            0,
            vec![0xCD, 0x43],
            Fault::NotPresent(0x43 * 8 + 2),
        ),
        (
            "past the table of interrupts",
            0,
            vec![0xCD, 0x49],
            general(0x49 * 8 + 2),
        ),
        ("an interrupt to data", 0, vec![0xCD, 0x44], general(DATA_0)),
        ("an interrupt to nowhere", 0, vec![0xCD, 0x45], general(0)),
        (
            "an interrupt to missing code",
            0,
            vec![0xCD, 0x47],
            Fault::NotPresent(MISSING_CODE),
        ),
        ("an interrupt past the end", 0, vec![0xCD, 0x48], general(0)),
        // What only ring 0 may do.
        ("CLI", 3, vec![0xFA], general(0)),
        ("STI", 3, vec![0xFB], general(0)),
        ("HLT", 3, vec![0xF4], general(0)),
        ("CLTS", 3, vec![0x0F, 0x06], general(0)),
        ("MOV EAX,CR0", 3, vec![0x0F, 0x20, 0xC0], general(0)),
        ("MOV CR3,EAX", 3, vec![0x0F, 0x22, 0xD8], general(0)),
        ("MOV DR7,EAX", 3, vec![0x0F, 0x23, 0xF8], general(0)),
        ("LMSW AX", 3, vec![0x0F, 0x01, 0xF0], general(0)),
        ("LGDT", 3, vec![0x0F, 0x01, 0x15, 0, 6, 0, 0], general(0)),
        ("LIDT", 3, vec![0x0F, 0x01, 0x1D, 6, 6, 0, 0], general(0)),
        ("LLDT", 3, system(2, THE_LOCAL_TABLE), general(0)),
        ("LTR", 3, system(3, OTHER_TASK), general(0)),
        // Ports: 21 and 43 are forbidden, and 100 is past the end of the map.
        ("IN AL,21", 3, vec![0xE4, 0x21], general(0)),
        ("IN AX,20", 3, vec![0x66, 0xE5, 0x20], general(0)),
        ("OUT 40,EAX", 3, vec![0xE7, 0x40], general(0)),
        (
            "IN AL,DX at 100",
            3,
            vec![0x66, 0xBA, 0, 1, 0xEC],
            general(0),
        ),
        // Tables and tasks.
        ("data as a table", 0, system(2, DATA_0), general(DATA_0)),
        ("a table in a table", 0, system(2, IN_LOCAL), general(4)),
        ("data as a task", 0, system(3, DATA_0), general(DATA_0)),
        ("no task", 0, system(3, 0), general(0)),
        ("a busy task", 0, system(3, THE_TASK), general(THE_TASK)),
        (
            "pages without protection",
            0,
            vec![0xB8, 0, 0, 0, 0x80, 0x0F, 0x22, 0xC0],
            general(0),
        ),
    ];
    for (what, ring, code, fault) in rules {
        let mut machine = Machine::in_ring(ring);
        let before = machine.cpu.clone();
        let vector = machine.run_to_interrupt(&code);
        assert_eq!(vector, fault.number(), "{what}: {fault:?}");
        let [found, ip, cs, flags] = machine.stack();
        assert_eq!(Some(found as u16), fault.code(), "{what}: {found:X}");
        assert_eq!(cs as u16, before.cs(), "{what}");
        // It would return to the instruction that failed, which is the last in each.
        let size = machine.cpu.code_size();
        let peek = |at: u32| machine.memory.get(at as usize).copied().unwrap_or(0);
        let line = Instruction::read(ip, size, peek);
        assert_eq!(line.next_address(), CODE + code.len() as u32, "{what}");
        assert_eq!(flags & 1 << 16, 1 << 16, "{what}: RF is set for a fault");
        assert_eq!(machine.cpu.ring(), 0, "{what}");
        assert_eq!(machine.cpu.ip, ROUTINES + vector as u32 * 16, "{what}");
    }
}

#[test]
fn what_is_allowed_works() {
    // In ring 3, as most of it depends on that.
    let cases: [(&str, &[u8]); 7] = [
        ("IN AL,20", &[0xE4, 0x20]),
        ("OUT 44,EAX", &[0xE7, 0x44]),
        ("loading no segment", &[0x31, 0xC0, 0x8E, 0xE0]),
        (
            "reading code of an inner ring that conforms",
            &[0x66, 0xB8, 0x48, 0, 0x8E, 0xE0, 0x64, 0xA0, 0, 0, 1, 0],
        ),
        ("reading its own code", &[0x2E, 0xA0, 0, 0, 1, 0]),
        ("SMSW AX", &[0x0F, 0x01, 0xE0]),
        ("SGDT [700]", &[0x0F, 0x01, 0x05, 0, 7, 0, 0]),
    ];
    for (what, code) in cases {
        println!("{what}");
        Machine::in_ring_3().run(code);
    }
    // One that grows down has all above its limit.
    let mut machine = Machine::new();
    machine.run(&[
        0x66, 0xB8, 0x60, 0, 0x8E, 0xE0, // MOV AX,0060, MOV FS,AX
        0x64, 0xA2, 0x00, 0x10, 0, 0, // MOV FS:[1000],AL
    ]);
}

#[test]
fn an_interrupt_changes_to_the_inner_rings_stack_and_back() {
    let mut machine = Machine::in_ring_3();
    machine.cpu.flags.set(Flags::INTERRUPTS, true);
    machine.cpu.registers[4] = OUTER_STACK - 8;
    machine.memory[ROUTINES as usize + 0x20 * 16] = 0xCF; // IRETD
    machine.put(&[0x90]);
    let before = machine.cpu.clone();
    let Machine { cpu, memory } = &mut machine;
    cpu.interrupt(memory, 0x20).unwrap();
    assert_eq!((cpu.ring(), cpu.cs(), cpu.ss()), (0, CODE_0, DATA_0));
    assert!(!cpu.flags.has(Flags::INTERRUPTS));
    assert_eq!(cpu.registers[4], INNER_STACK - 20);
    let flags = before.flags.to_bits();
    let expected = [CODE, CODE_3 as u32, flags, OUTER_STACK - 8, DATA_3 as u32];
    assert_eq!(machine.stack(), expected);
    assert_eq!(machine.tick(), Tick::Done);
    assert_eq!(machine.cpu.segments, before.segments);
    assert_eq!(machine.cpu.registers, before.registers);
    assert_eq!(machine.cpu.flags.to_bits(), flags);
}

#[test]
fn gates_say_how_wide_and_whether_interrupts_go_on() {
    let mut machine = Machine::new();
    machine.cpu.flags.set(Flags::INTERRUPTS, true);
    machine.put(&[0xCD, 0x40]);
    assert_eq!(machine.tick(), Tick::Done);
    assert!(machine.cpu.flags.has(Flags::INTERRUPTS));
    assert_eq!(machine.cpu.registers[4], INNER_STACK - 12);

    let mut machine = Machine::new();
    machine.cpu.flags.set(Flags::INTERRUPTS, true);
    machine.put(&[0xCD, 0x41]);
    assert_eq!(machine.tick(), Tick::Done);
    assert!(!machine.cpu.flags.has(Flags::INTERRUPTS));
    assert_eq!((machine.cpu.cs(), machine.cpu.ip), (CODE_16, 0x8410));
    assert_eq!(machine.cpu.code_size(), Size::Word);
    assert_eq!(machine.cpu.registers[4], INNER_STACK - 6);

    // Code that conforms runs in the ring that it was called from.
    let mut machine = Machine::in_ring_3();
    machine.put(&[0xCD, 0x46]);
    assert_eq!(machine.tick(), Tick::Done);
    assert_eq!((machine.cpu.ring(), machine.cpu.cs()), (3, CONFORMING | 3));
    assert_eq!(machine.cpu.ss(), DATA_3);
}

#[test]
fn a_call_gate_copies_its_numbers_to_the_inner_stack() {
    let mut machine = Machine::in_ring_3();
    machine.memory[0x9000..0x9003].copy_from_slice(&[0xCA, 8, 0]); // RETF 8
    machine.put(&[0x6A, 0x11, 0x6A, 0x22, 0x9A, 0, 0, 0, 0, 0x7B, 0]);
    for _ in 0..3 {
        assert_eq!(machine.tick(), Tick::Done);
    }
    assert_eq!((machine.cpu.ring(), machine.cpu.ip), (0, 0x9000));
    let expected = [
        CODE + 11,
        CODE_3 as u32,
        0x22,
        0x11,
        OUTER_STACK - 8,
        DATA_3 as u32,
    ];
    assert_eq!(machine.stack(), expected);
    assert_eq!(machine.tick(), Tick::Done);
    assert_eq!((machine.cpu.ring(), machine.cpu.ip), (3, CODE + 11));
    assert_eq!(machine.cpu.registers[4], OUTER_STACK, "both are taken off");
}

#[test]
fn an_outer_ring_gets_no_segment_it_may_not_use() {
    let mut machine = Machine::new();
    let Machine { cpu, memory } = &mut machine;
    cpu.load_segment(memory, 4, DATA_3).unwrap();
    cpu.load_segment(memory, 5, CONFORMING).unwrap();
    machine.return_to(CODE_3, 2, DATA_3);
    machine.tick();
    let selectors = machine.cpu.segments.map(|segment| segment.selector);
    assert_eq!(selectors, [0, CODE_3, DATA_3, 0, DATA_3, CONFORMING]);
}

#[test]
fn what_ring_3_may_not_change_in_the_flags_stays() {
    // PUSH 3202, POPFD: interrupts on, and ports for everyone.
    let code = [0x68, 0x02, 0x32, 0, 0, 0x9D];
    let mut machine = Machine::in_ring_3();
    machine.run(&code);
    assert_eq!(machine.cpu.flags.to_bits(), 2);
    let mut machine = Machine::new();
    machine.run(&code);
    assert_eq!(machine.cpu.flags.to_bits(), 0x3202);
    // With that, ring 3 may use every port and hold interrupts off.
    let mut machine = Machine::new();
    machine.return_to(CODE_3, 0x3202, DATA_3);
    machine.tick();
    machine.run(&[0xFA, 0xE4, 0x21, 0xFB]);
}

/// Intel's manual has a table of which two errors make a double one. Others are handled one
/// after the other.
#[test]
fn a_fault_while_calling_about_another() {
    // Interrupt 13's own gate is missing, and so is that for a missing segment.
    let mut machine = Machine::new();
    for vector in [11, 13] {
        machine.memory[INTERRUPTS as usize + vector * 8 + 5] = 0x0E;
    }
    let vector = machine.run_to_interrupt(&[0x66, 0xB8, 0xF8, 0x0F, 0x8E, 0xD8]);
    assert_eq!((vector, machine.cpu.ip), (13, ROUTINES + 8 * 16));
    assert_eq!(machine.stack(), [0, CODE + 4]);

    // An invalid instruction isn't one that counts for that, so the missing gate is next.
    let mut machine = Machine::new();
    machine.memory[INTERRUPTS as usize + 6 * 8 + 5] = 0x0E;
    machine.run_to_interrupt(&[0x0F, 0xFF]);
    assert_eq!(machine.cpu.ip, ROUTINES + 11 * 16);
    assert_eq!(
        machine.stack(),
        [6 * 8 + 3, CODE],
        "and it came from outside"
    );

    // With nothing for the double one either, a PC restarts.
    let mut machine = Machine::new();
    for vector in [8, 11, 13] {
        machine.memory[INTERRUPTS as usize + vector * 8 + 5] = 0x0E;
    }
    machine.put(&[0x66, 0xB8, 0xF8, 0x0F, 0x8E, 0xD8]);
    machine.tick();
    assert_eq!(machine.tick(), Tick::Stopped(Stop::Shutdown));
}

#[test]
fn a_bad_inner_stack_is_the_tasks_fault() {
    let cases = [
        (0, Fault::BadTask(1)),
        (PAST_THE_END, Fault::BadTask(0xFF9)),
        (DATA_3, Fault::BadTask(0x21)),
        (READ_ONLY, Fault::BadTask(READ_ONLY | 1)),
        (MISSING_DATA, Fault::Stack(MISSING_DATA | 1)),
    ];
    for (stack, fault) in cases {
        let mut machine = Machine::in_ring_3();
        machine.memory.write_dword(TASK + 8, stack as u32);
        // Its own routine has to be in ring 3, as the way to ring 0 is broken.
        let at = INTERRUPTS + fault.number() as u32 * 8;
        machine
            .memory
            .write_dword(at, (CODE_3 as u32) << 16 | 0x9500);
        let Machine { cpu, memory } = &mut machine;
        cpu.interrupt(memory, 0x20).unwrap();
        assert_eq!(machine.cpu.ip, 0x9500, "{fault:?}");
        let [code] = machine.stack();
        assert_eq!(Some(code as u16), fault.code(), "{fault:?}");
    }
}

#[test]
fn switching_tasks_stops_with_a_name_before_it_happens() {
    let cases: [(&str, u8, &[u8]); 5] = [
        ("a jump to a task", 0, &[0xEA, 0, 0, 0, 0, 0xA0, 0]),
        ("a call to a task", 0, &[0x9A, 0, 0, 0, 0, 0xA0, 0]),
        ("a jump to its gate", 3, &[0xEA, 0, 0, 0, 0, 0x8B, 0]),
        ("an interrupt", 3, &[0xCD, 0x42]),
        // PUSHFD, OR [ESP],4000, POPFD, IRETD
        (
            "a return from one",
            0,
            &[0x9C, 0x81, 0x0C, 0x24, 0, 0x40, 0, 0, 0x9D, 0xCF],
        ),
    ];
    for (what, ring, code) in cases {
        let mut machine = Machine::in_ring(ring);
        machine.put(code);
        let (before, done) = loop {
            let before = machine.cpu.clone();
            let done = machine.tick();
            if done != Tick::Done {
                break (before, done);
            }
        };
        assert_eq!(done, Tick::Stopped(Stop::Task), "{what}");
        assert_eq!(machine.cpu, before, "{what}");
    }
}

#[test]
fn virtual_8086_mode_stops_with_a_name_before_it_happens() {
    let mut machine = Machine::new();
    machine.return_to(0x1000, 1 << 17 | 2, 0x2000);
    let before = machine.cpu.clone();
    assert_eq!(machine.tick(), Tick::Stopped(Stop::Virtual));
    assert_eq!(machine.cpu, before);
}

#[test]
fn programs_can_ask_what_a_selector_is() {
    /// What it is, the ring, the selector in BX, the instruction that looks at it, and what EAX
    /// is then. `None` if the program can't know.
    type Look<'a> = (&'a str, u8, u16, &'a [u8], Option<u32>);
    let cases: [Look; 15] = [
        ("LAR", 0, SMALL, &[0x0F, 0x02, 0xC3], Some(0x0000_9300)),
        ("LAR", 0, DATA_0, &[0x0F, 0x02, 0xC3], Some(0x00C0_9300)),
        ("LAR of a gate", 3, GATE, &[0x0F, 0x02, 0xC3], Some(0xEC00)),
        ("LAR inwards", 3, DATA_0, &[0x0F, 0x02, 0xC3], None),
        ("LAR of nothing", 0, 0, &[0x0F, 0x02, 0xC3], None),
        ("LSL", 0, SMALL, &[0x0F, 0x03, 0xC3], Some(0xFF)),
        ("LSL", 0, DATA_0, &[0x0F, 0x03, 0xC3], Some(0xFFFF_FFFF)),
        (
            "LSL of a task",
            0,
            THE_TASK,
            &[0x0F, 0x03, 0xC3],
            Some(0x87),
        ),
        ("LSL of a gate", 0, GATE, &[0x0F, 0x03, 0xC3], None),
        ("VERR", 0, CODE_0, &[0x0F, 0x00, 0xE3], Some(0)),
        ("VERR", 0, RUN_ONLY, &[0x0F, 0x00, 0xE3], None),
        ("VERR", 3, CONFORMING, &[0x0F, 0x00, 0xE3], Some(0)),
        ("VERW", 0, DATA_0, &[0x0F, 0x00, 0xEB], Some(0)),
        ("VERW", 0, READ_ONLY, &[0x0F, 0x00, 0xEB], None),
        ("VERW", 3, DATA_0, &[0x0F, 0x00, 0xEB], None),
    ];
    for (what, ring, selector, look, expected) in cases {
        let mut machine = Machine::in_ring(ring);
        let Machine { cpu, memory } = &mut machine;
        if let SMALL | DATA_0 = selector {
            cpu.load_segment(memory, 4, selector).ok();
        }
        cpu.set_bx(selector);
        cpu.registers[0] = 0;
        machine.run(look);
        let found = machine.cpu.flags.zero().then_some(machine.cpu.registers[0]);
        assert_eq!(found, expected, "{what} {selector:X}");
        if expected.is_none() {
            assert_eq!(machine.cpu.registers[0], 0, "{what} leaves it alone");
        }
    }
}

#[test]
fn a_routine_can_lower_a_selector_to_its_callers_ring() {
    let mut machine = Machine::new();
    (machine.cpu.registers[0], machine.cpu.registers[1]) = (DATA_0 as u32, CODE_3 as u32);
    machine.run(&[0x63, 0xC8]); // ARPL AX,CX
    assert_eq!(machine.cpu.ax(), DATA_0 | 3);
    assert!(machine.cpu.flags.zero());
    machine.run(&[0x63, 0xC8]);
    assert_eq!(machine.cpu.ax(), DATA_0 | 3);
    assert!(!machine.cpu.flags.zero());
}

#[test]
fn the_tables_registers_can_be_stored() {
    let mut machine = Machine::in_ring_3();
    machine.run(&[
        0x0F, 0x00, 0xC0, // SLDT AX
        0x0F, 0x00, 0xC9, // STR CX
    ]);
    assert_eq!(machine.cpu.ax(), THE_LOCAL_TABLE);
    assert_eq!(machine.cpu.cx(), THE_TASK);
    // The task is marked as busy.
    machine.change(THE_TASK, |high| {
        assert_eq!(high >> 8 & 0xF, 0xB);
        high
    });
}

#[test]
fn real_mode_has_none_of_these_instructions() {
    let cases: [&[u8]; 9] = [
        &[0x0F, 0x00, 0xC0], // SLDT
        &[0x0F, 0x00, 0xC8], // STR
        &[0x0F, 0x00, 0xD0], // LLDT
        &[0x0F, 0x00, 0xD8], // LTR
        &[0x0F, 0x00, 0xE0], // VERR
        &[0x0F, 0x00, 0xE8], // VERW
        &[0x0F, 0x02, 0xC0], // LAR
        &[0x0F, 0x03, 0xC0], // LSL
        &[0x63, 0xC0],       // ARPL
    ];
    for code in cases {
        let mut memory = vec![0; 0x10_0000];
        memory[0x500..0x500 + code.len()].copy_from_slice(code);
        let mut cpu = Cpu::new();
        cpu.jump_to(0, 0x500);
        cpu.set_sp(0x100);
        assert_eq!(cpu.tick(&mut memory), Tick::Interrupted(6), "{code:X?}");
    }
}

#[test]
fn a_16_bit_stack_wraps_and_leaves_the_rest_of_esp() {
    let mut machine = Machine::new();
    let Machine { cpu, memory } = &mut machine;
    cpu.load_segment(memory, 2, STACK_16).unwrap();
    cpu.registers[4] = 0x1234_0000;
    machine.run(&[0x50]); // PUSH EAX
    assert_eq!(machine.cpu.registers[4], 0x1234_FFFC);
}

/// With 16-bit addresses, FFFF is followed by 0. The recordings of a real chip show it, though
/// only in segments of 64 KB, and they have no `SGDT` or `LGDT`. We take it to be the same in a
/// larger segment and for those two.
#[test]
fn the_second_part_of_a_value_can_be_back_at_the_start() {
    const START: u32 = 0x20_0000;
    let machine = || {
        let mut machine = Machine::new();
        let Machine { cpu, memory } = &mut machine;
        cpu.load_segment(memory, 4, DATA_0).unwrap();
        cpu.segments[4].base = START;
        // What would be read if it went on.
        memory.write_dword(START + 0x1_0000, 0xFFFF_FFFF);
        machine
    };
    let mut stores = machine();
    stores.run(&[0x64, 0x67, 0x0F, 0x01, 0x06, 0xFE, 0xFF]); // SGDT FS:[FFFE]
    assert_eq!(stores.memory.read_word(START + 0xFFFE), 0xB7);
    assert_eq!(stores.memory.read_dword(START), SEGMENTS);

    let mut loads = machine();
    loads.memory.write_word(START + 0xFFFE, 0xB7);
    loads.memory.write_dword(START, SEGMENTS);
    loads.run(&[0x64, 0x67, 0x0F, 0x01, 0x16, 0xFE, 0xFF]); // LGDT FS:[FFFE]
    assert_eq!(loads.cpu.segment_table.base, SEGMENTS);

    let mut bounds = machine();
    bounds.memory.write_dword(START, 5);
    bounds.cpu.registers[0] = 3;
    bounds.run(&[0x64, 0x67, 0x62, 0x06, 0xFC, 0xFF]); // BOUND EAX,FS:[FFFC]

    let mut pointer = machine();
    pointer.memory.write_dword(START + 0xFFFC, 0x1234_5678);
    pointer.memory.write_word(START, READ_ONLY);
    pointer.run(&[0x64, 0x67, 0xC4, 0x06, 0xFC, 0xFF]); // LES EAX,FS:[FFFC]
    assert_eq!(pointer.cpu.registers[0], 0x1234_5678);
    assert_eq!(pointer.cpu.es(), READ_ONLY);
}

#[test]
fn room_on_the_stack_has_to_be_inside_its_segment() {
    let mut machine = Machine::new();
    let Machine { cpu, memory } = &mut machine;
    cpu.load_segment(memory, 2, SMALL).unwrap();
    cpu.registers[4] = 0x20;
    cpu.registers[5] = 0x1234;
    machine.put(&[0xC8, 0x40, 0, 0]); // ENTER 0040,00
    assert_eq!(machine.tick(), Tick::Interrupted(12));
    assert_eq!(machine.stack(), [0, CODE]);
    assert_eq!(machine.cpu.registers[5], 0x1234);
}

mod pages {
    use super::*;

    const DIRECTORY: u32 = 0x10_0000;
    const PAGES: u32 = 0x10_1000;
    const THERE: u32 = 1;
    const WRITABLE: u32 = 2;
    const FOR_ALL: u32 = 4;
    const USED: u32 = 0x20;
    const CHANGED: u32 = 0x40;

    /// The first 4 MB, each page where it would be anyway.
    fn with_pages(ring: u8) -> Machine {
        let mut machine = Machine::in_ring(ring);
        let all = THERE | WRITABLE | FOR_ALL;
        machine.memory.write_dword(DIRECTORY, PAGES | all);
        for page in 0..1024 {
            let entry = page << 12 | all;
            machine.memory.write_dword(PAGES + page * 4, entry);
        }
        machine.cpu.control[3] = DIRECTORY;
        machine.cpu.control[0] |= 1 << 31;
        machine
    }

    fn set(machine: &mut Machine, page: u32, entry: u32) {
        machine.memory.write_dword(PAGES + page * 4, entry);
        machine.cpu.forget_pages();
    }

    #[test]
    fn a_page_can_be_anywhere_and_notes_its_use() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x200, 0x30_0000 | THERE | WRITABLE);
        machine.memory[0x30_0123] = 0x5A;
        machine.run(&[0xA0, 0x23, 0x01, 0x20, 0]); // MOV AL,[200123]
        assert_eq!(machine.cpu.al(), 0x5A);
        let entry = PAGES + 0x200 * 4;
        let found = machine.memory.read_dword(entry);
        assert_eq!(found & 0xFFF, THERE | WRITABLE | USED);
        machine.run(&[0xA2, 0x24, 0x01, 0x20, 0]); // MOV [200124],AL
        assert_eq!(machine.memory[0x30_0124], 0x5A);
        let found = machine.memory.read_dword(entry);
        assert_eq!(found & 0xFFF, THERE | WRITABLE | USED | CHANGED);
        assert_ne!(machine.memory.read_dword(DIRECTORY) & USED, 0);
    }

    #[test]
    fn a_missing_page_can_be_added_and_the_instruction_runs_again() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x3F0, 0);
        // ADD ESP,4, MOV DWORD [101FC0],00300007, IRETD
        let routine = [
            0x83, 0xC4, 0x04, 0xC7, 0x05, 0xC0, 0x1F, 0x10, 0x00, 0x07, 0x00, 0x30, 0x00, 0xCF,
        ];
        let at = ROUTINES as usize + 14 * 16;
        machine.memory[at..at + routine.len()].copy_from_slice(&routine);
        machine.memory[0x30_0123] = 0x5A;
        machine.put(&[0xA0, 0x23, 0x01, 0x3F, 0]); // MOV AL,[3F0123]
        assert_eq!(machine.tick(), Tick::Interrupted(14));
        assert_eq!(machine.cpu.control[2], 0x3F_0123);
        assert_eq!(machine.stack(), [0, CODE]);
        for _ in 0..3 {
            assert_eq!(machine.tick(), Tick::Done);
        }
        assert_eq!(machine.cpu.ip, CODE);
        assert_eq!(machine.tick(), Tick::Done);
        assert_eq!(machine.cpu.al(), 0x5A);
    }

    #[test]
    fn who_may_do_what_with_a_page() {
        // MOV AL,[3F0000] and MOV [3F0000],AL
        let (read, write) = ([0xA0, 0, 0, 0x3F, 0], [0xA2, 0, 0, 0x3F, 0]);
        // The bits of the code: there, written, in ring 3.
        let cases = [
            (0, 0, read, Some(0)),
            (0, 0, write, Some(2)),
            (3, 0, read, Some(4)),
            (3, 0, write, Some(6)),
            (0, THERE, read, None),
            (0, THERE, write, None), // ring 0 may write everywhere
            (3, THERE, read, Some(5)),
            (3, THERE | WRITABLE, write, Some(7)),
            (3, THERE | FOR_ALL, read, None),
            (3, THERE | FOR_ALL, write, Some(7)),
            (3, THERE | FOR_ALL | WRITABLE, write, None),
        ];
        for (ring, entry, code, expected) in cases {
            let mut machine = with_pages(ring);
            set(&mut machine, 0x3F0, 0x3F_0000 | entry);
            machine.put(&code);
            let what = format!("ring {ring}, {entry}, {code:X?}");
            let expected_tick = expected.map_or(Tick::Done, |_| Tick::Interrupted(14));
            assert_eq!(machine.tick(), expected_tick, "{what}");
            if let Some(expected) = expected {
                assert_eq!(machine.stack(), [expected], "{what}");
            }
        }
        // The directory has a say too.
        let mut machine = with_pages(3);
        machine
            .memory
            .write_dword(DIRECTORY, PAGES | THERE | FOR_ALL);
        machine.put(&write);
        assert_eq!(machine.tick(), Tick::Interrupted(14));
    }

    #[test]
    fn an_access_over_the_end_of_a_page_does_all_or_nothing() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x201, 0x30_0000 | THERE);
        machine.cpu.registers[0] = 0x1122_3344;
        machine.run(&[0xA3, 0xFE, 0x0F, 0x20, 0]); // MOV [200FFE],EAX
        assert_eq!(machine.memory.read_word(0x20_0FFE), 0x3344);
        assert_eq!(machine.memory.read_word(0x30_0000), 0x1122);
        machine.run(&[0x8B, 0x1D, 0xFE, 0x0F, 0x20, 0]); // MOV EBX,[200FFE]
        assert_eq!(machine.cpu.registers[3], 0x1122_3344);

        set(&mut machine, 0x201, 0);
        machine.cpu.registers[0] = 0;
        machine.put(&[0xA3, 0xFE, 0x0F, 0x20, 0]);
        assert_eq!(machine.tick(), Tick::Interrupted(14));
        assert_eq!(machine.cpu.control[2], 0x20_1000);
        assert_eq!(machine.memory.read_word(0x20_0FFE), 0x3344);
    }

    #[test]
    fn code_can_be_on_a_missing_page() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x201, 0);
        // The first byte of a long instruction is the last of its page.
        machine.memory[0x20_0FFF] = 0xB8;
        machine.cpu.ip = 0x20_0FFF;
        assert_eq!(machine.tick(), Tick::Interrupted(14));
        assert_eq!(machine.cpu.control[2], 0x20_1000);
        assert_eq!(machine.stack(), [0, 0x20_0FFF]);
    }

    /// Programs count on it: they change the table, and then load CR3.
    #[test]
    fn a_page_is_remembered_until_cr3_is_loaded() {
        let mut machine = with_pages(0);
        machine.memory[0x20_0000] = 1;
        machine.memory[0x30_0000] = 2;
        let read = [0xA0, 0, 0, 0x20, 0]; // MOV AL,[200000]
        machine.run(&read);
        machine.memory.write_dword(PAGES + 0x200 * 4, 0x30_0003);
        machine.run(&read);
        assert_eq!(machine.cpu.al(), 1);
        machine.run(&[0x0F, 0x20, 0xD8, 0x0F, 0x22, 0xD8]); // MOV EAX,CR3, MOV CR3,EAX
        machine.run(&read);
        assert_eq!(machine.cpu.al(), 2);
    }

    /// Nothing is stored in the room that `ENTER` makes, but it has to be there.
    #[test]
    fn room_on_the_stack_has_to_be_there() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x3F0, 0);
        machine.cpu.registers[4] = 0x3F_1008;
        machine.cpu.registers[5] = 0x1234;
        machine.put(&[0xC8, 0x08, 0, 0]); // ENTER 0008,00
        machine.tick();
        assert_eq!(machine.cpu.control[2], 0x3F_0FFC);
        assert_eq!(machine.cpu.registers[5], 0x1234);
    }

    /// What the processor reads from a task's notes ends there, and so may the page.
    #[test]
    fn a_task_can_end_with_its_page() {
        const END: u32 = 0x20_1000;
        let mut machine = with_pages(3);
        set(&mut machine, END >> 12, 0);
        // The stack for ring 0 is the last thing on the page.
        machine.cpu.task.base = END - 10;
        machine.memory.write_dword(END - 6, INNER_STACK);
        machine.memory.write_word(END - 2, DATA_0);
        machine.put(&[0xCD, 0x40]); // INT 40
        assert_eq!(machine.tick(), Tick::Done);
        assert_eq!(machine.cpu.ring(), 0);

        // So is the map of the ports, which here has its last byte in its own offset.
        let mut machine = with_pages(3);
        set(&mut machine, END >> 12, 0);
        machine.cpu.task.base = END - 104;
        machine.memory.write_word(END - 2, 0x60);
        machine.put(&[0xE4, 0x38]); // IN AL,38
        assert_eq!(machine.tick(), Tick::Done);
    }

    #[test]
    fn waiting_looks_at_no_page() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x201, 0);
        machine.memory[0x20_0FFF] = 0xF4; // HLT
        machine.cpu.ip = 0x20_0FFF;
        for _ in 0..3 {
            assert_eq!(machine.tick(), Tick::Halted);
        }
        assert_eq!(machine.cpu.control[2], 0);
    }

    /// A port that was read can't be read again, so the page is checked first.
    #[test]
    fn a_port_is_not_read_for_a_missing_page() {
        struct Ports(Vec<u8>, usize);
        impl Bus for Ports {
            fn read(&mut self, address: u32) -> u8 {
                self.0.read(address)
            }
            fn write(&mut self, address: u32, value: u8) {
                self.0.write(address, value)
            }
            fn input(&mut self, _: u16) -> u8 {
                self.1 += 1;
                0
            }
        }
        let mut machine = with_pages(0);
        set(&mut machine, 0x3F0, 0);
        machine.put(&[0x6C]); // INSB
        machine.cpu.registers[7] = 0x3F_0000;
        let mut ports = Ports(machine.memory, 0);
        assert_eq!(machine.cpu.tick(&mut ports), Tick::Interrupted(14));
        assert_eq!(ports.1, 0);
    }

    #[test]
    fn a_second_page_fault_makes_a_double_one() {
        let mut machine = with_pages(0);
        set(&mut machine, 0x3F0, 0);
        set(&mut machine, INTERRUPTS >> 12, 0);
        machine.put(&[0xA0, 0, 0, 0x3F, 0]);
        assert_eq!(machine.tick(), Tick::Stopped(Stop::Shutdown));
    }
}

#[test]
fn an_entry_can_be_read_without_a_processor() {
    let [low, high] = entry(0x1234_5678, 0xF_FFFF, 0xC09A);
    let entry = Descriptor { low, high };
    assert_eq!((entry.base(), entry.limit()), (0x1234_5678, 0xFFFF_FFFF));
    assert!(entry.rights().is_code() && entry.rights().is_wide());
    let [low, high] = gate(CODE_3, 0x1234_5678, 0xEC02);
    let entry = Descriptor { low, high };
    assert!(!entry.rights().is_segment());
    assert_eq!(entry.rights().ring(), 3);
    assert_eq!(entry.target(), (CODE_3, 0x1234_5678));
}
