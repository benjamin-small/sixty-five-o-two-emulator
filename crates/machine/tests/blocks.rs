//! Dividing a routine into blocks that run from start to end.

use emu6502_machine::{Block, CodeMap, FlatMachine, Machine, Way, WayKind};

const MOST: usize = 200;

/// A program at 0600 with its code found, going by routines that are known.
fn load(program: &[u8], known: &[u16]) -> (FlatMachine, CodeMap) {
    let machine = FlatMachine::with_program(0x0600, program).unwrap();
    let mut code = CodeMap::default();
    code.known.push(0x0600);
    code.known.extend(known);
    code.find(&machine);
    (machine, code)
}

fn blocks(program: &[u8], known: &[u16]) -> Vec<Block> {
    let (machine, code) = load(program, known);
    code.blocks(&machine, 0x0600, MOST)
}

/// Where each block starts, and the text of its instructions.
fn texts(blocks: &[Block]) -> Vec<(u16, Vec<String>)> {
    let text = |block: &Block| block.instructions.iter().map(|it| it.to_string()).collect();
    blocks.iter().map(|it| (it.start, text(it))).collect()
}

const fn way(to: u16, kind: WayKind) -> Way {
    Way {
        to,
        kind,
        leaves: false,
    }
}

const fn leaving(to: u16, kind: WayKind) -> Way {
    Way {
        to,
        kind,
        leaves: true,
    }
}

#[test]
fn a_routine_without_branches_is_one_block() {
    // LDA #$01, JSR $0606, RTS. A call comes back, so it divides nothing.
    let found = blocks(&[0xA9, 0x01, 0x20, 0x06, 0x06, 0x60, 0x60], &[]);
    let lines = ["LDA #$01", "JSR $0606", "RTS"].map(String::from);
    assert_eq!(texts(&found), [(0x0600, lines.to_vec())]);
    assert_eq!(found[0].ways, []);
}

#[test]
fn a_loop_goes_back_to_its_start() {
    // DEX, BNE back to it, RTS
    let found = blocks(&[0xCA, 0xD0, 0xFD, 0x60], &[]);
    assert_eq!(found.len(), 2);
    let ways = [way(0x0600, WayKind::Taken), way(0x0603, WayKind::NotTaken)];
    assert_eq!(found[0].ways, ways);
    assert_eq!((found[1].start, &found[1].ways[..]), (0x0603, &[][..]));
}

/// The branch skips one instruction, and both ways meet again after it.
#[test]
fn a_block_ends_where_another_way_arrives() {
    // BEQ over INX, then INY, RTS
    let found = blocks(&[0xF0, 0x01, 0xE8, 0xC8, 0x60], &[]);
    let starts: Vec<u16> = found.iter().map(|it| it.start).collect();
    assert_eq!(starts, [0x0600, 0x0602, 0x0603]);
    assert_eq!(found[1].ways, [way(0x0603, WayKind::On)]);
}

#[test]
fn a_jump_back_into_a_block_divides_it() {
    // INX, INY, JMP to the INY
    let found = blocks(&[0xE8, 0xC8, 0x4C, 0x01, 0x06], &[]);
    assert_eq!(found[0].ways, [way(0x0601, WayKind::On)]);
    assert_eq!(found[1].ways, [way(0x0601, WayKind::Jump)]);
    assert_eq!(found.len(), 2);
}

/// An old trick: `BIT $01A9` skips the `LDA #$01` that is inside it. Both run on into
/// what comes after.
#[test]
fn an_instruction_inside_another_meets_it_afterwards() {
    // BEQ into the BIT, BIT $01A9, RTS
    let found = blocks(&[0xF0, 0x01, 0x2C, 0xA9, 0x01, 0x60], &[]);
    let lines: Vec<_> = texts(&found)
        .into_iter()
        .map(|(at, it)| (at, it.join(", ")))
        .collect();
    let expected = [
        (0x0600, "BEQ $0603"),
        (0x0602, "BIT $01A9"),
        (0x0603, "LDA #$01"),
        (0x0605, "RTS"),
    ];
    assert_eq!(lines, expected.map(|(at, it)| (at, it.to_string())));
    assert_eq!(found[1].ways, [way(0x0605, WayKind::On)]);
    assert_eq!(found[2].ways, [way(0x0605, WayKind::On)]);
}

#[test]
fn going_to_another_routine_leaves() {
    // BEQ to 0605, JMP to 0606. 0605 is known, and runs on into 0606.
    let program = [0xF0, 0x03, 0x4C, 0x06, 0x06, 0xE8, 0x60];
    let found = blocks(&program, &[0x0605, 0x0606]);
    let starts: Vec<u16> = found.iter().map(|it| it.start).collect();
    assert_eq!(starts, [0x0600, 0x0602]);
    let ways = [
        leaving(0x0605, WayKind::Taken),
        way(0x0602, WayKind::NotTaken),
    ];
    assert_eq!(found[0].ways, ways);
    assert_eq!(found[1].ways, [leaving(0x0606, WayKind::Jump)]);

    let (machine, code) = load(&program, &[0x0605, 0x0606]);
    let next = code.blocks(&machine, 0x0605, MOST);
    assert_eq!(next[0].ways, [leaving(0x0606, WayKind::On)]);
}

/// Nobody has a name for it, but a JSR says that a routine starts there.
#[test]
fn what_something_calls_is_a_routine() {
    // JSR $0607, then INX, BNE to 0607, RTS, then INY, RTS
    let program = [0x20, 0x07, 0x06, 0xE8, 0xD0, 0x01, 0x60, 0xC8, 0x60];
    let (machine, code) = load(&program, &[]);
    assert_eq!(code.routines(&machine), [0x0600, 0x0607]);
    let found = code.blocks(&machine, 0x0600, MOST);
    assert_eq!(found[0].ways[0], leaving(0x0607, WayKind::Taken));
}

#[test]
fn an_address_belongs_to_the_routine_that_gets_there() {
    // JSR $0605, RTS, a byte of data, then DEX, BNE back to it, RTS, then INX
    let program = [
        0x20, 0x05, 0x06, 0x60, 0x12, 0xCA, 0xD0, 0xFD, 0x60, 0xE8, 0x60,
    ];
    let (machine, code) = load(&program, &[]);
    for (address, start) in [
        (0x0600, 0x0600),
        (0x0603, 0x0600),
        (0x0605, 0x0605),
        (0x0608, 0x0605),
    ] {
        assert_eq!(code.routine_at(&machine, address), start, "{address:04X}");
    }
    // Nothing gets to these, so each is where it starts.
    assert_eq!(code.routine_at(&machine, 0x0609), 0x0609);
    assert_eq!(code.routine_at(&machine, 0xC000), 0xC000);
    assert_eq!(code.routine_at(&machine, 0x0002), 0x0002);
}

/// Where routines start in a program at 0600 that came without names.
fn unnamed(program: &[u8]) -> Vec<u16> {
    let machine = FlatMachine::with_program(0x0600, program).unwrap();
    let mut code = CodeMap::default();
    code.find(&machine);
    code.routines(&machine)
}

#[test]
fn a_routine_is_found_however_many_others_are_between() {
    // JMP past forty routines that are only RTS, to where each is called, then RTS
    const OTHERS: u16 = 40;
    let rest = 0x0603 + OTHERS;
    let jump = |opcode, to: u16| [opcode, to as u8, (to >> 8) as u8];
    let mut program = jump(0x4C, rest).to_vec();
    program.extend([0x60; OTHERS as usize]);
    program.extend((0..OTHERS).flat_map(|it| jump(0x20, 0x0603 + it)));
    program.push(0x60);
    let (machine, code) = load(&program, &[]);
    assert_eq!(code.routines(&machine).len(), 1 + OTHERS as usize);
    assert_eq!(code.routine_at(&machine, rest), 0x0600);
}

#[test]
fn code_that_nothing_calls_is_a_routine_too() {
    // JSR $0608, INX, BNE back to the start, RTS, then the one that it calls
    let program = [0x20, 0x08, 0x06, 0xE8, 0xD0, 0xFA, 0x60, 0x00, 0x60];
    assert_eq!(unnamed(&program), [0x0600, 0x0608]);
}

#[test]
fn a_routine_starts_where_nothing_leads_to_even_if_some_of_it_is_lower() {
    // DEX, RTS, then the start: LDX #$03, JMP $0600
    let program = [0xCA, 0x60, 0xA2, 0x03, 0x4C, 0x00, 0x06];
    let mut machine = FlatMachine::with_program(0x0600, &program).unwrap();
    machine.cpu_mut().jump_to(0x0602);
    let mut code = CodeMap::default();
    code.find(&machine);
    assert_eq!(code.routines(&machine), [0x0602]);
    assert_eq!(code.routine_at(&machine, 0x0601), 0x0602);
    assert_eq!(code.routine_at(&machine, 0x0602), 0x0602);
}

#[test]
fn nothing_follows_where_it_cannot_be_known_or_it_stops() {
    for end in [0x60, 0x40, 0x00, 0x02] {
        // RTS, RTI, BRK, JAM
        assert_eq!(blocks(&[0xE8, end], &[])[0].ways, [], "{end:02X}");
        assert_eq!(blocks(&[0xE8, end], &[])[0].instructions.len(), 2);
    }
    // JMP ($0314)
    assert_eq!(blocks(&[0x6C, 0x14, 0x03], &[])[0].ways, []);
}

/// After a branch that is always taken, a program can have a table.
#[test]
fn it_does_not_run_on_into_data() {
    // LDA #$01, BNE over two bytes, RTS
    let machine =
        FlatMachine::with_program(0x0600, &[0xA9, 0x01, 0xD0, 0x02, 0x12, 0x34, 0x60]).unwrap();
    let mut code = CodeMap::default();
    code.known_data.extend([0x0604, 0x0605]);
    code.find(&machine);
    let found = code.blocks(&machine, 0x0600, MOST);
    assert_eq!(found[0].ways, [way(0x0606, WayKind::Taken)]);
    assert_eq!(found.len(), 2);
}

#[test]
fn nonsense_gets_an_answer_no_longer_than_its_limit() {
    // Every kind of byte, over all of memory: branches everywhere.
    let mut machine = FlatMachine::new();
    let mut seed = 1_u32;
    for address in 0..=0xFFFF {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        machine.poke(address, (seed >> 16) as u8);
    }
    let code = CodeMap::default();
    for start in (0..=0xFFFF).step_by(997) {
        let found = code.blocks(&machine, start, 50);
        assert!((1..=50).contains(&found.len()));
        assert_eq!(found[0].start, start);
    }
    assert_eq!(code.blocks(&machine, 0, 0), []);

    // NOP everywhere, which never ends and comes around to where it began
    for address in 0..=0xFFFF {
        machine.poke(address, 0xEA);
    }
    let found = code.blocks(&machine, 0x8000, 50);
    assert_eq!(found[0].instructions.len(), 0x10000);
    assert_eq!(found[0].ways, [way(0x8000, WayKind::On)]);
}

/// Someone can name a line without cutting its routine in two.
#[test]
fn a_known_place_inside_a_routine_does_not_end_it() {
    // LDX #$05, DEX, BNE back to DEX, RTS. Then RTS, which nothing leads to.
    let program = [0xA2, 0x05, 0xCA, 0xD0, 0xFD, 0x60, 0x60];
    let machine = FlatMachine::with_program(0x0600, &program).unwrap();
    let mut code = CodeMap::default();
    code.known.push(0x0600);
    code.known_places = vec![0x0602, 0x0606];
    code.find(&machine);
    assert_eq!(code.routines(&machine), [0x0600, 0x0606]);
    assert_eq!(code.routine_at(&machine, 0x0602), 0x0600);
    assert!(code.blocks(&machine, 0x0600, MOST)[0]
        .ways
        .iter()
        .all(|way| !way.leaves));
}
