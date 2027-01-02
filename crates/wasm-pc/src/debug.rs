//! The debugger's parts as plain JavaScript objects, in both directions.

use emu6502_js::{get, is_plain_object, keys, to_js};
use emu6502_pc::x86::{Cpu, Size};
use emu6502_pc::{
    Access, Address, Ahead, Asked, Breakpoint, Call, CallKind, Cause, Comparison, Condition, Event,
    Goal, Pause, Pc, Request, Stop, Subject, Touch, When,
};
use js_sys::Array;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

use crate::{state, Line};

/// Something that the program asks of DOS or the BIOS.
#[derive(Serialize)]
pub struct RequestState {
    interrupt: u8,
    number: Option<u8>,
    name: String,
    does: Option<&'static str>,
}

impl From<Request> for RequestState {
    fn from(request: Request) -> Self {
        Self {
            interrupt: request.interrupt,
            number: request.has_number().then_some(request.number),
            name: request.to_string(),
            does: request.name(),
        }
    }
}

#[derive(Serialize)]
struct AskedState {
    from: u32,
    from_segment: u16,
    for_program: Option<u32>,
    for_program_segment: Option<u16>,
    interrupt: u8,
    number: Option<u8>,
    name: String,
    description: String,
    result: Option<String>,
    times: u32,
}

pub fn asked_to_js<'a>(asked: impl Iterator<Item = &'a Asked>) -> JsValue {
    let asked = asked.cloned().map(|it| {
        let Asked {
            from,
            for_program,
            request,
            description,
            result,
            times,
        } = it;
        let RequestState {
            interrupt,
            number,
            name,
            ..
        } = request.into();
        AskedState {
            from: from.linear(),
            from_segment: from.segment,
            for_program: for_program.map(|it| it.linear()),
            for_program_segment: for_program.map(|it| it.segment),
            interrupt,
            number,
            name,
            description,
            result,
            times,
        }
    });
    to_js(&asked.collect::<Vec<_>>())
}

/// Why a PC can't go on. The names are those that `emu6502 dos run --json` has too.
pub fn stop_to_js(stop: Option<Stop>) -> JsValue {
    #[derive(Serialize)]
    struct StopState {
        reason: &'static str,
        message: String,
        code: Option<u8>,
        address: Option<u32>,
        segment: Option<u16>,
        request: Option<RequestState>,
    }
    to_js(&stop.map(|stop| {
        let (reason, at, code, request) = match stop {
            Stop::Finished { code } => ("finished", None, Some(code), None),
            Stop::Unknown { request, at } => ("unknown_request", Some(at), None, Some(request)),
            Stop::NoMode { at, .. } => ("unknown_mode", Some(at), None, None),
            Stop::Fault { at, .. } => ("fault", Some(at), None, None),
            Stop::Task { at } => ("task_switch", Some(at), None, None),
            Stop::Virtual { at } => ("virtual_8086", Some(at), None, None),
            Stop::Shutdown => ("shutdown", None, None, None),
            Stop::Halted => ("halted", None, None, None),
            Stop::NoMoreInput => ("no_more_input", None, None, None),
        };
        StopState {
            reason,
            message: stop.to_string(),
            code,
            address: at.map(Address::linear),
            segment: at.map(|at| at.segment),
            request: request.map(RequestState::from),
        }
    }))
}

// Conditions

#[derive(Serialize, Deserialize)]
#[serde(remote = "Comparison")]
enum ComparisonSign {
    #[serde(rename = "=")]
    Equal,
    #[serde(rename = "<>")]
    NotEqual,
    #[serde(rename = "<")]
    Less,
    #[serde(rename = ">")]
    Greater,
}

/// A register or flag by its letters, or the address of a byte or two.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum SubjectName {
    Place(u32),
    Named(String),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConditionState {
    subject: SubjectName,
    #[serde(with = "ComparisonSign")]
    comparison: Comparison,
    value: u32,
    /// How many bytes it looks at in memory.
    #[serde(default)]
    size: Option<u8>,
}

impl From<Condition> for ConditionState {
    fn from(condition: Condition) -> Self {
        let Condition {
            subject,
            comparison,
            value,
        } = condition;
        let (subject, size) = match subject {
            Subject::Byte(address) => (SubjectName::Place(address), Some(1)),
            Subject::Word(address) => (SubjectName::Place(address), Some(2)),
            _ => (SubjectName::Named(subject.to_string()), None),
        };
        Self {
            subject,
            comparison,
            value,
            size,
        }
    }
}

impl TryFrom<ConditionState> for Condition {
    type Error = String;

    fn try_from(state: ConditionState) -> Result<Self, String> {
        let subject = match (state.subject, state.size) {
            (SubjectName::Place(address), None | Some(1)) => Subject::Byte(address),
            (SubjectName::Place(address), Some(2)) => Subject::Word(address),
            (SubjectName::Place(_), Some(_)) => return Err("\"size\" should be 1 or 2".into()),
            (SubjectName::Named(name), _) => subject(&name)?,
        };
        Ok(Self {
            subject,
            comparison: state.comparison,
            value: state.value,
        })
    }
}

/// The register or flag with a name.
pub fn subject(name: &str) -> Result<Subject, String> {
    Subject::named(name).ok_or_else(|| format!("'{name}' is not a register or a flag"))
}

pub fn condition_to_js(condition: Condition) -> JsValue {
    to_js(&ConditionState::from(condition))
}

/// An address in text, as a segment and an offset or as one number.
pub fn address_in(text: &str) -> Option<u32> {
    let number = |text: &str, digits| {
        let is_good = (1..=digits).contains(&text.len());
        u32::from_str_radix(text, 16).ok().filter(|_| is_good)
    };
    match text.split_once(':') {
        Some((segment, offset)) => Some(number(segment, 4)? * 16 + number(offset, 4)?),
        None => number(text.strip_prefix('$')?, 8),
    }
}

fn condition_from_js(value: JsValue) -> Result<Option<Condition>, String> {
    if value.is_null() || value.is_undefined() {
        return Ok(None);
    }
    if let Some(text) = value.as_string() {
        let condition = Condition::parse(&text, address_in);
        return condition.map(Some).map_err(|error| error.to_string());
    }
    let state: ConditionState =
        serde_wasm_bindgen::from_value(value).map_err(|error| error.to_string())?;
    state.try_into().map(Some)
}

// Breakpoints

#[derive(Serialize)]
struct BreakpointState {
    first: u32,
    last: u32,
    when: &'static str,
    interrupt: Option<u8>,
    number: Option<u8>,
    condition: Option<ConditionState>,
    enabled: bool,
    hits: u32,
}

pub fn breakpoints_to_js(breakpoints: &[Breakpoint]) -> JsValue {
    let states = breakpoints.iter().map(|it| {
        let (when, interrupt, number) = match it.when {
            When::Run => ("run", None, None),
            When::Read => ("read", None, None),
            When::Written => ("written", None, None),
            When::Changed => ("changed", None, None),
            When::Asked { interrupt, number } => ("asked", interrupt, number),
        };
        BreakpointState {
            first: it.first,
            last: it.last,
            when,
            interrupt,
            number,
            condition: it.condition.map(ConditionState::from),
            enabled: it.enabled,
            hits: it.hits,
        }
    });
    to_js(&states.collect::<Vec<_>>())
}

/// Read a list where each one is an address, or an object without the parts
/// that are as usual.
pub fn breakpoints_from_js(list: &JsValue) -> Result<Vec<Breakpoint>, String> {
    let wrong = "expected a list of breakpoints";
    let items = js_sys::try_iter(list).ok().flatten().ok_or(wrong)?;
    items
        .map(|item| breakpoint_from_js(&item.map_err(|_| wrong)?))
        .collect()
}

fn breakpoint_from_js(item: &JsValue) -> Result<Breakpoint, String> {
    let address = |value: &JsValue| {
        serde_wasm_bindgen::from_value::<u32>(value.clone())
            .map_err(|_| "a breakpoint needs an address, as one number".to_string())
    };
    if !is_plain_object(item) {
        return Ok(Breakpoint::new(address(item)?, When::Run));
    }
    let known = [
        "address",
        "first",
        "last",
        "when",
        "interrupt",
        "number",
        "condition",
        "enabled",
        "hits",
    ];
    for key in keys(item) {
        let name = key.as_string().unwrap_or_default();
        if !known.contains(&name.as_str()) {
            return Err(format!("a breakpoint has no \"{name}\""));
        }
    }
    let part = |name: &str| Some(get(item, &name.into())).filter(|value| !value.is_undefined());
    let byte = |name: &str| match part(name).filter(|value| !value.is_null()) {
        Some(value) => serde_wasm_bindgen::from_value::<u8>(value)
            .map(Some)
            .map_err(|_| format!("\"{name}\" should be a number from 0 to 255")),
        None => Ok(None),
    };
    let (interrupt, number) = (byte("interrupt")?, byte("number")?);
    let when = match part("when") {
        Some(name) => match name.as_string().as_deref() {
            Some("run") => When::Run,
            Some("read") => When::Read,
            Some("written") => When::Written,
            Some("changed") => When::Changed,
            Some("asked") => When::Asked { interrupt, number },
            _ => return Err("\"when\" should be run, read, written, changed or asked".into()),
        },
        None => When::Run,
    };
    let first = match part("first").or(part("address")) {
        Some(first) => address(&first)?,
        // Where the program asks from doesn't matter.
        None if matches!(when, When::Asked { .. }) => 0,
        None => address(&JsValue::UNDEFINED)?,
    };
    let last = part("last").map_or(Ok(first), |last| address(&last))?;
    if first > last {
        return Err("a breakpoint's last address comes before its first".into());
    }
    let usual = Breakpoint::new(first, when);
    let enabled = match part("enabled") {
        Some(value) => value
            .as_bool()
            .ok_or("\"enabled\" should be true or false")?,
        None => usual.enabled,
    };
    let hits = match part("hits") {
        Some(value) => serde_wasm_bindgen::from_value(value)
            .map_err(|_| "\"hits\" should be a whole number")?,
        None => usual.hits,
    };
    Ok(Breakpoint {
        first,
        last,
        when,
        condition: condition_from_js(part("condition").unwrap_or(JsValue::NULL))?,
        enabled,
        hits,
    })
}

// Calls

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CallState {
    from: u32,
    from_segment: u16,
    to: u32,
    to_segment: u16,
    back: u32,
    back_segment: u16,
    stack: u32,
    stack_segment: u16,
    frame: u32,
    frame_segment: u16,
    kind: KindName,
    interrupt: Option<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum KindName {
    Near,
    Far,
    Asked,
    Interrupt,
}

impl From<Call> for CallState {
    fn from(call: Call) -> Self {
        let Call {
            from,
            to,
            back,
            stack,
            frame,
            kind,
        } = call;
        let (kind, interrupt) = match kind {
            CallKind::Near => (KindName::Near, None),
            CallKind::Far => (KindName::Far, None),
            CallKind::Asked(interrupt) => (KindName::Asked, Some(interrupt)),
            CallKind::Interrupt(interrupt) => (KindName::Interrupt, Some(interrupt)),
        };
        Self {
            from: from.linear(),
            from_segment: from.segment,
            to: to.linear(),
            to_segment: to.segment,
            back: back.linear(),
            back_segment: back.segment,
            stack: stack.linear(),
            stack_segment: stack.segment,
            frame: frame.linear(),
            frame_segment: frame.segment,
            kind,
            interrupt,
        }
    }
}

impl TryFrom<CallState> for Call {
    type Error = String;

    fn try_from(state: CallState) -> Result<Self, String> {
        let place = |address, segment| {
            crate::address_in_segment(address, segment)
                .ok_or_else(|| format!("{address} isn't in segment {segment}"))
        };
        let interrupt = state
            .interrupt
            .ok_or("this kind of call has an \"interrupt\"");
        Ok(Self {
            from: place(state.from, state.from_segment)?,
            to: place(state.to, state.to_segment)?,
            back: place(state.back, state.back_segment)?,
            stack: place(state.stack, state.stack_segment)?,
            frame: place(state.frame, state.frame_segment)?,
            kind: match state.kind {
                KindName::Near => CallKind::Near,
                KindName::Far => CallKind::Far,
                KindName::Asked => CallKind::Asked(interrupt?),
                KindName::Interrupt => CallKind::Interrupt(interrupt?),
            },
        })
    }
}

pub fn calls_to_js(calls: &[Call]) -> JsValue {
    to_js(
        &calls
            .iter()
            .copied()
            .map(CallState::from)
            .collect::<Vec<_>>(),
    )
}

pub fn calls_from_js(list: JsValue) -> Result<Vec<Call>, String> {
    if !Array::is_array(&list) {
        return Err("expected a list of calls".into());
    }
    let calls: Vec<CallState> =
        serde_wasm_bindgen::from_value(list).map_err(|error| error.to_string())?;
    calls.into_iter().map(Call::try_from).collect()
}

pub fn goal_to_js(goal: Option<Goal>) -> JsValue {
    #[derive(Serialize)]
    struct GoalState {
        kind: &'static str,
        address: Option<u32>,
    }
    to_js(&goal.map(|goal| {
        let (kind, address) = match goal {
            Goal::Instruction => ("instruction", None),
            Goal::Address(address) => ("address", Some(address)),
            Goal::Wide => ("wide", None),
            Goal::Over { back, .. } => ("over", back),
            Goal::Out { back, .. } => ("out", Some(back)),
        };
        GoalState { kind, address }
    }))
}

/// What the next instruction will do.
pub fn ahead_to_js(pc: &Pc, ahead: Ahead) -> JsValue {
    // Not `RequestState` with `flatten`, which makes a `Map` of it.
    #[derive(Serialize)]
    struct AheadRequest {
        interrupt: u8,
        number: Option<u8>,
        name: String,
        does: Option<&'static str>,
        description: String,
    }
    #[derive(Serialize)]
    struct AccessState {
        address: u32,
        from: u8,
        to: u8,
        is_write: bool,
        for_pages: bool,
    }
    #[derive(Serialize)]
    struct AheadState {
        instruction: Line,
        interrupt: Option<u8>,
        request: Option<AheadRequest>,
        accesses: Vec<AccessState>,
        #[serde(serialize_with = "state::serialize_cpu")]
        cpu: Cpu,
        takes_branch: Option<bool>,
    }
    let access = |it: &Access| AccessState {
        address: it.address,
        from: it.from,
        to: it.to,
        is_write: it.is_write,
        for_pages: it.for_pages,
    };
    to_js(&AheadState {
        takes_branch: ahead.takes_branch(),
        instruction: Line::at(pc, pc.next_address()),
        interrupt: match ahead.event {
            Event::Interrupted(interrupt) => Some(interrupt),
            _ => None,
        },
        request: ahead.request.map(|request| {
            let description = request.describe(pc);
            let RequestState {
                interrupt,
                number,
                name,
                does,
            } = request.into();
            AheadRequest {
                interrupt,
                number,
                name,
                does,
                description,
            }
        }),
        accesses: ahead.accesses.iter().map(access).collect(),
        cpu: ahead.cpu,
    })
}

/// What the running methods give back.
#[derive(Serialize)]
pub struct RunResult {
    cycles: u32,
    stop: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    hit: Option<Hit>,
}

#[derive(Serialize)]
struct Hit {
    breakpoint: usize,
    address: u32,
    segment: Option<u16>,
    from: Option<u8>,
    to: Option<u8>,
    by: Option<By>,
    request: Option<RequestState>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum By {
    Instruction(u32),
    Other(&'static str),
}

impl RunResult {
    /// `finished` is what to call it if it got to where it was going, and `limit` if it ran for
    /// all the ticks it was given.
    pub fn new(
        pc: &Pc,
        (cycles, pause): (u64, Pause),
        finished: &'static str,
        limit: &'static str,
    ) -> Self {
        let at = |breakpoint, address: Address| Hit {
            breakpoint,
            address: address.linear(),
            segment: Some(address.segment),
            from: None,
            to: None,
            by: None,
            request: None,
        };
        let (stop, hit) = match pause {
            Pause::TickLimit => (limit, None),
            Pause::Stopped(_) => ("stopped", None),
            Pause::Waiting(_) => ("waiting", None),
            Pause::Arrived => (finished, None),
            Pause::Reached {
                breakpoint,
                address,
            } => ("breakpoint", Some(at(breakpoint, address))),
            Pause::Asked {
                breakpoint,
                request,
            } => {
                let from = match pc.arrived() {
                    Some(_) => pc.asked_from(),
                    None => pc.next_address(),
                };
                let hit = Hit {
                    request: Some(request.into()),
                    ..at(breakpoint, from)
                };
                ("breakpoint", Some(hit))
            }
            Pause::Touched {
                breakpoint,
                touch: Touch { address, from, to },
                by,
            } => {
                let (by, request) = match by {
                    Cause::Instruction(address) => (By::Instruction(address.linear()), None),
                    Cause::Interrupt => (By::Other("interrupt"), None),
                    Cause::Request(request) => (By::Other("request"), Some(request.into())),
                };
                let hit = Hit {
                    breakpoint,
                    address,
                    segment: None,
                    from: Some(from),
                    to: Some(to),
                    by: Some(by),
                    request,
                };
                ("breakpoint", Some(hit))
            }
        };
        Self {
            cycles: cycles as u32,
            stop,
            hit,
        }
    }
}

/// The highest value that a register or a flag can have.
pub fn highest(subject: Subject) -> u32 {
    match subject {
        Subject::Register(_, Size::Dword) => u32::MAX,
        Subject::Register(_, Size::Byte) | Subject::Byte(_) => 0xFF,
        Subject::Flag(_) => 1,
        _ => 0xFFFF,
    }
}
