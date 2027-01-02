//! The PC's debugger and the 6502's are two pieces of code. Here matching programs run in both,
//! and must pause for the same reasons in the same order.

mod common;

use common::{at, pc_with};
use emu6502_machine::{self as other, FlatMachine};
use emu6502_pc as pc;

/// Instructions that both programs have, in the order of the source below.
const PLACES: [&str; 8] = [
    "start", "again", "count", "loop", "end", "add", "read", "return",
];

// start:  X or CX = 3
// again:  call add
// count:  count down
// loop:   back to again, unless that is 0
// end:    end: jump to end
// add:    add 1 to the byte at 200
// read:   read it
// return: return
const ON_6502: &[u8] = &[
    0xA2, 0x03, 0x20, 0x0B, 0x06, 0xCA, 0xD0, 0xFA, 0x4C, 0x08, 0x06, 0xEE, 0x00, 0x02, 0xAD, 0x00,
    0x02, 0x60,
];
const AT_6502: [u16; 8] = [0x600, 0x602, 0x605, 0x606, 0x608, 0x60B, 0x60E, 0x611];
const ON_PC: &[u8] = &[
    0xB9, 0x03, 0x00, 0xE8, 0x05, 0x00, 0x49, 0x75, 0xFA, 0xEB, 0xFE, 0xFE, 0x06, 0x00, 0x02, 0xA0,
    0x00, 0x02, 0xC3,
];
const AT_PC: [u16; 8] = [0x100, 0x103, 0x106, 0x107, 0x109, 0x10B, 0x10F, 0x112];

/// Something a person does with a debugger.
#[derive(Clone, Copy)]
enum Do {
    /// Pause when this happens at a place, or to the byte.
    Pause(When),
    /// The same, if the counter has this value.
    PauseIf(When, &'static str, &'static str),
    Run,
    Step,
    Over,
    Out,
    To(&'static str),
    Back,
}
use Do::*;

#[derive(Clone, Copy)]
enum When {
    Run(&'static str),
    Read,
    Written,
    Changed,
}

fn place(name: &str) -> usize {
    PLACES.iter().position(|place| *place == name).unwrap()
}

fn on_6502(script: &[Do]) -> Vec<String> {
    use other::{Breakpoint, Condition, Debugger, Goal, History, Pause};
    let mut machine = FlatMachine::with_program(0x0600, ON_6502).unwrap();
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    let name = |address| PLACES[AT_6502.iter().position(|it| *it == address).unwrap()];
    let breakpoint = |when, condition: Option<&str>| {
        let (address, when) = match when {
            When::Run(name) => (AT_6502[place(name)], other::When::Run),
            When::Read => (0x200, other::When::Read),
            When::Written => (0x200, other::When::Written),
            When::Changed => (0x200, other::When::Changed),
        };
        Breakpoint {
            condition: condition.map(|text| text.parse::<Condition>().unwrap()),
            ..Breakpoint::new(address, when)
        }
    };
    let mut told = Vec::new();
    for action in script {
        debugger.goal = match action {
            Pause(when) => {
                debugger.add(breakpoint(*when, None));
                continue;
            }
            PauseIf(when, condition, _) => {
                debugger.add(breakpoint(*when, Some(condition)));
                continue;
            }
            Back => {
                history.back(&mut debugger, &mut machine, 1);
                let next = machine.cpu.next_instruction().unwrap();
                told.push(format!(
                    "back at {}, {} calls",
                    name(next),
                    debugger.calls.len()
                ));
                continue;
            }
            Run => None,
            Step => Some(Goal::Instruction),
            Over => Some(debugger.over(&machine)),
            Out => debugger.out(),
            To(name) => Some(Goal::Address(AT_6502[place(name)])),
        };
        let (_, pause) = history.run(&mut debugger, &mut machine, 10_000);
        let why = match pause {
            Pause::CycleLimit => "never".into(),
            Pause::Arrived => "arrived".into(),
            Pause::Reached { breakpoint, .. } => format!("reached {breakpoint}"),
            Pause::Touched {
                breakpoint,
                touch,
                by,
            } => {
                let other::Cause::Instruction(by) = by else {
                    panic!()
                };
                format!(
                    "touched {breakpoint} {} {} by {}",
                    touch.from,
                    touch.to,
                    name(by)
                )
            }
            pause => panic!("{pause:?}"),
        };
        let next = machine.cpu.next_instruction().map_or("?", name);
        let calls = debugger.calls.iter().map(|call| name(call.from));
        told.push(format!(
            "{why} at {next}, called from {:?}",
            calls.collect::<Vec<_>>()
        ));
    }
    told
}

fn on_pc(script: &[Do]) -> Vec<String> {
    use pc::{Breakpoint, Condition, Debugger, Goal, History, Pause};
    let mut machine = pc_with(ON_PC, "");
    let (mut debugger, mut history) = (Debugger::default(), History::default());
    let name = |address: pc::Address| {
        PLACES[AT_PC
            .iter()
            .position(|it| *it as u32 == address.offset)
            .unwrap()]
    };
    let breakpoint = |when, condition: Option<&str>| {
        let (offset, when) = match when {
            When::Run(name) => (AT_PC[place(name)], pc::When::Run),
            When::Read => (0x200, pc::When::Read),
            When::Written => (0x200, pc::When::Written),
            When::Changed => (0x200, pc::When::Changed),
        };
        Breakpoint {
            condition: condition.map(|text| Condition::parse(text, |_| None).unwrap()),
            ..Breakpoint::new(at(offset).linear(), when)
        }
    };
    let mut told = Vec::new();
    for action in script {
        debugger.goal = match action {
            Pause(when) => {
                debugger.add(breakpoint(*when, None));
                continue;
            }
            PauseIf(when, _, condition) => {
                debugger.add(breakpoint(*when, Some(condition)));
                continue;
            }
            Back => {
                history.back(&mut debugger, &mut machine, 1);
                let next = name(machine.next_address());
                told.push(format!("back at {next}, {} calls", debugger.calls.len()));
                continue;
            }
            Run => None,
            Step => Some(Goal::Instruction),
            Over => Some(debugger.over(&machine)),
            Out => debugger.out(),
            To(name) => Some(Goal::Address(at(AT_PC[place(name)]).linear())),
        };
        let (_, pause) = history.run(&mut debugger, &mut machine, 10_000);
        let why = match pause {
            Pause::TickLimit => "never".into(),
            Pause::Arrived => "arrived".into(),
            Pause::Reached { breakpoint, .. } => format!("reached {breakpoint}"),
            Pause::Touched {
                breakpoint,
                touch,
                by,
            } => {
                let pc::Cause::Instruction(by) = by else {
                    panic!()
                };
                format!(
                    "touched {breakpoint} {} {} by {}",
                    touch.from,
                    touch.to,
                    name(by)
                )
            }
            pause => panic!("{pause:?}"),
        };
        let next = match pause {
            // The 6502 can stop between any two cycles, and so isn't at an instruction.
            Pause::TickLimit => "?",
            _ => name(machine.next_address()),
        };
        let calls = debugger.calls.iter().map(|call| name(call.from));
        told.push(format!(
            "{why} at {next}, called from {:?}",
            calls.collect::<Vec<_>>()
        ));
    }
    told
}

#[test]
fn both_debuggers_pause_for_the_same_reasons() {
    let scripts: &[&[Do]] = &[
        &[Step, Step, Step, Step, Step, Step, Back, Back, Step],
        &[Step, Over, Over, Over, Over, Back, Over],
        &[To("read"), Out, To("read"), Back, Back, Out],
        &[
            Pause(When::Run("add")),
            Run,
            Step,
            Out,
            Run,
            Over,
            Over,
            Over,
            Over,
        ],
        &[Pause(When::Changed), Run, Run, Run, Back, Back, Run],
        &[Pause(When::Read), Pause(When::Written), Run, Run, Run, Run],
        // Being at a breakpoint says more than having finished a step.
        &[
            Pause(When::Run("again")),
            Step,
            Over,
            Pause(When::Written),
            Over,
            Out,
        ],
        &[PauseIf(When::Run("add"), "x = 1", "cx = 1"), Run, Out],
        &[PauseIf(When::Changed, "0200 = 2", "cx = 2"), Run, Step],
        &[Step, Out, To("end"), Step, Over, Back],
    ];
    for (number, script) in scripts.iter().enumerate() {
        let (one, two) = (on_6502(script), on_pc(script));
        assert_eq!(one, two, "script {number}");
        assert!(!one.is_empty());
    }
}
