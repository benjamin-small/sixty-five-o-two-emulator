//! The debugger's parts as plain JavaScript objects, in both directions.

use emu6502_c64::machine::{
    Block, Breakpoint, Call, CallKind, Cause, Comparison, Condition, Goal, Pause, Subject, Touch,
    Use, UseKind, Way, WayKind, When,
};
use js_sys::Array;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

use crate::state::{get, is_plain_object, keys, to_js};
use crate::Line;

// Names. JavaScript has them as text.

#[derive(Serialize, Deserialize)]
#[serde(remote = "When", rename_all = "lowercase")]
enum WhenName {
    Run,
    Read,
    Written,
    Changed,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CallKind", rename_all = "lowercase")]
enum CallKindName {
    Subroutine,
    Brk,
    Irq,
    Nmi,
}

#[derive(Serialize)]
#[serde(remote = "UseKind", rename_all = "lowercase")]
enum UseKindName {
    Call,
    Jump,
    Branch,
    Read,
    Write,
    Change,
}

#[derive(Serialize)]
struct UseState {
    by: u16,
    address: u16,
    #[serde(with = "UseKindName")]
    kind: UseKind,
}

pub fn uses_to_js(uses: &[Use]) -> JsValue {
    let uses = uses
        .iter()
        .map(|&Use { by, address, kind }| UseState { by, address, kind });
    to_js(&uses.collect::<Vec<_>>())
}

#[derive(Serialize)]
#[serde(remote = "WayKind", rename_all = "camelCase")]
enum WayKindName {
    On,
    Jump,
    Taken,
    NotTaken,
}

#[derive(Serialize)]
struct WayState {
    to: u16,
    #[serde(with = "WayKindName")]
    kind: WayKind,
    leaves: bool,
}

#[derive(Serialize)]
struct BlockState {
    start: u16,
    lines: Vec<Line>,
    ways: Vec<WayState>,
}

pub fn blocks_to_js(blocks: Vec<Block>) -> JsValue {
    let blocks = blocks.into_iter().map(|block| BlockState {
        start: block.start,
        lines: block.instructions.into_iter().map(Line::from).collect(),
        ways: block
            .ways
            .into_iter()
            .map(|Way { to, kind, leaves }| WayState { to, kind, leaves })
            .collect(),
    });
    to_js(&blocks.collect::<Vec<_>>())
}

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

/// A register or flag by its letters, or the address of a byte.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum SubjectName {
    Byte(u16),
    Named(String),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConditionState {
    subject: SubjectName,
    #[serde(with = "ComparisonSign")]
    comparison: Comparison,
    value: u16,
}

impl From<Condition> for ConditionState {
    fn from(condition: Condition) -> Self {
        let Condition {
            subject,
            comparison,
            value,
        } = condition;
        Self {
            subject: match subject.name() {
                Some(name) => SubjectName::Named(name.into()),
                None => match subject {
                    Subject::Byte(address) => SubjectName::Byte(address),
                    _ => unreachable!("only bytes have no name"),
                },
            },
            comparison,
            value,
        }
    }
}

impl TryFrom<ConditionState> for Condition {
    type Error = String;

    fn try_from(state: ConditionState) -> Result<Self, String> {
        Ok(Self {
            subject: match state.subject {
                SubjectName::Byte(address) => Subject::Byte(address),
                SubjectName::Named(name) => Subject::named(&name)
                    .ok_or_else(|| format!("'{name}' is not a register or a flag"))?,
            },
            comparison: state.comparison,
            value: state.value,
        })
    }
}

pub fn condition_to_js(condition: Condition) -> JsValue {
    to_js(&ConditionState::from(condition))
}

fn condition_from_js(value: JsValue) -> Result<Option<Condition>, String> {
    if value.is_null() || value.is_undefined() {
        return Ok(None);
    }
    if let Some(text) = value.as_string() {
        return Condition::parse(&text, |_| None)
            .map(Some)
            .map_err(|error| error.to_string());
    }
    let state: ConditionState =
        serde_wasm_bindgen::from_value(value).map_err(|error| error.to_string())?;
    state.try_into().map(Some)
}

/// A breakpoint, other than its condition, which can also be text.
#[derive(Serialize, Deserialize)]
struct BreakpointState {
    first: u16,
    last: u16,
    #[serde(with = "WhenName")]
    when: When,
    bank: Option<u16>,
    #[serde(skip_deserializing)]
    condition: Option<ConditionState>,
    enabled: bool,
    hits: u32,
}

pub fn breakpoints_to_js(breakpoints: &[Breakpoint]) -> JsValue {
    let states: Vec<_> = breakpoints
        .iter()
        .map(|it| BreakpointState {
            first: it.first,
            last: it.last,
            when: it.when,
            bank: it.bank,
            condition: it.condition.map(ConditionState::from),
            enabled: it.enabled,
            hits: it.hits,
        })
        .collect();
    to_js(&states)
}

/// Read a list where each one is an address, or an object without the parts
/// that are as usual.
pub fn breakpoints_from_js(list: &JsValue) -> Result<Vec<Breakpoint>, String> {
    let items = js_sys::try_iter(list).ok().flatten();
    items
        .ok_or("expected a list of breakpoints")?
        .map(|item| breakpoint_from_js(&item.map_err(|_| "expected a list of breakpoints")?))
        .collect()
}

fn breakpoint_from_js(item: &JsValue) -> Result<Breakpoint, String> {
    let address = |value: &JsValue| {
        serde_wasm_bindgen::from_value::<u16>(value.clone())
            .map_err(|_| "a breakpoint needs an address from 0 to 65535".to_string())
    };
    if !is_plain_object(item) {
        return Ok(Breakpoint::new(address(item)?, When::Run));
    }
    let known = [
        "address",
        "first",
        "last",
        "when",
        "bank",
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
    let first = address(
        &part("first")
            .or(part("address"))
            .unwrap_or(JsValue::UNDEFINED),
    )?;
    let last = part("last").map_or(Ok(first), |last| address(&last))?;
    if first > last {
        return Err("a breakpoint's last address comes before its first".into());
    }
    let usual = Breakpoint::new(first, When::Run);
    let when = match part("when") {
        Some(name) => WhenName::deserialize(serde_wasm_bindgen::Deserializer::from(name))
            .map_err(|_| "\"when\" should be run, read, written or changed")?,
        None => usual.when,
    };
    let bank = match part("bank").filter(|value| !value.is_null()) {
        Some(value) => {
            Some(serde_wasm_bindgen::from_value(value).map_err(|_| "\"bank\" should be a number")?)
        }
        None => usual.bank,
    };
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
        bank,
        condition: condition_from_js(part("condition").unwrap_or(JsValue::NULL))?,
        enabled,
        hits,
    })
}

pub fn addresses_from_js(list: &JsValue) -> Result<Vec<u16>, String> {
    let wrong = "expected a list of addresses from 0 to 65535";
    let items = js_sys::try_iter(list).ok().flatten().ok_or(wrong)?;
    items
        .map(|item| serde_wasm_bindgen::from_value(item.ok()?).ok())
        .collect::<Option<_>>()
        .ok_or_else(|| wrong.into())
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Call", deny_unknown_fields)]
struct CallState {
    from: u16,
    to: u16,
    sp: u8,
    #[serde(with = "CallKindName")]
    kind: CallKind,
}

#[derive(Serialize, Deserialize)]
struct CallItem(#[serde(with = "CallState")] Call);

pub fn calls_to_js(calls: &[Call]) -> JsValue {
    to_js(&calls.iter().copied().map(CallItem).collect::<Vec<_>>())
}

pub fn calls_from_js(list: JsValue) -> Result<Vec<Call>, String> {
    if !Array::is_array(&list) {
        return Err("expected a list of calls".into());
    }
    let calls: Vec<CallItem> =
        serde_wasm_bindgen::from_value(list).map_err(|error| error.to_string())?;
    Ok(calls.into_iter().map(|CallItem(call)| call).collect())
}

pub fn goal_to_js(goal: Option<Goal>) -> JsValue {
    #[derive(Serialize)]
    struct GoalState {
        kind: &'static str,
        address: Option<u16>,
    }
    to_js(&goal.map(|goal| {
        let (kind, address) = match goal {
            Goal::Instruction => ("instruction", None),
            Goal::Frame(_) => ("frame", None),
            Goal::Address(address) => ("address", Some(address)),
            Goal::Over { back, .. } => ("over", back),
            Goal::Out { back, .. } => ("out", Some(back)),
        };
        GoalState { kind, address }
    }))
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
    address: u16,
    from: Option<u8>,
    to: Option<u8>,
    by: Option<By>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum By {
    Instruction(u16),
    Other(&'static str),
}

impl RunResult {
    /// `finished` is what to call it if it got to where it was going.
    pub fn new((cycles, pause): (u64, Pause), finished: &'static str) -> Self {
        let (stop, hit) = match pause {
            Pause::CycleLimit => ("cycles", None),
            Pause::Jammed => ("jammed", None),
            Pause::Arrived => (finished, None),
            Pause::Reached {
                breakpoint,
                address,
            } => {
                let hit = Hit {
                    breakpoint,
                    address,
                    from: None,
                    to: None,
                    by: None,
                };
                ("breakpoint", Some(hit))
            }
            Pause::Touched {
                breakpoint,
                touch: Touch { address, from, to },
                by,
            } => {
                let hit = Hit {
                    breakpoint,
                    address,
                    from: Some(from),
                    to: Some(to),
                    by: Some(match by {
                        Cause::Instruction(address) => By::Instruction(address),
                        Cause::Interrupt => By::Other("interrupt"),
                        Cause::Hardware => By::Other("hardware"),
                    }),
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
