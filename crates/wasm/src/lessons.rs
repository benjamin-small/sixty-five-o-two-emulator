//! Lessons, and judging their steps.

use std::cell::RefCell;

use emu6502_c64::machine::{Debugger, Machine};
use emu6502_lessons::{Attempt, Lesson, Now, Paragraph, Place, Span, Step};
use js_sys::Function;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::error;
use crate::state::to_js;

/// Our lessons, in the order to take them.
#[wasm_bindgen(unchecked_return_type = "Lesson[]")]
pub fn lessons() -> JsValue {
    let ours = Lesson::ours();
    to_js(&ours.iter().map(LessonState::from).collect::<Vec<_>>())
}

/// Read a lesson from text. Throws an `Error` that names the line of a mistake.
#[wasm_bindgen(js_name = readLesson, unchecked_return_type = "Lesson")]
pub fn read_lesson(text: &str) -> Result<JsValue, JsError> {
    let lesson = Lesson::read(text).map_err(error)?;
    Ok(to_js(&LessonState::from(&lesson)))
}

/// Someone's try at a step of a lesson. A machine's `judge` says whether it is done.
///
/// After starting the program again, make a new one.
#[wasm_bindgen(js_name = Attempt)]
pub struct JsAttempt(Attempt);

#[wasm_bindgen(js_class = Attempt)]
impl JsAttempt {
    /// For a step's `done`, such as `["paused", "lives = 9"]`. Throws an `Error` for one that
    /// doesn't exist.
    #[wasm_bindgen(constructor)]
    pub fn new(done: Vec<String>) -> Result<JsAttempt, JsError> {
        let checks: Result<Vec<_>, _> = done.iter().map(|it| it.parse()).collect();
        Ok(Self(Attempt::new(&checks.map_err(error)?)))
    }

    /// Whether everything was so at the same time, at some moment.
    #[wasm_bindgen(getter)]
    pub fn done(&self) -> bool {
        self.0.done
    }

    /// How often someone has moved the paused machine on.
    #[wasm_bindgen(getter)]
    pub fn steps(&self) -> u32 {
        self.0.steps
    }

    /// How many of those were a single clock cycle.
    #[wasm_bindgen(getter)]
    pub fn ticks(&self) -> u32 {
        self.0.ticks
    }

    /// Whether someone has gone back.
    #[wasm_bindgen(getter, js_name = wentBack)]
    pub fn went_back(&self) -> bool {
        self.0.went_back
    }
}

impl JsAttempt {
    pub(crate) fn look<M: Machine>(
        &mut self,
        machine: &M,
        debugger: &Debugger,
        now: JsValue,
        find: &Function,
    ) -> Result<bool, JsValue> {
        let now: NowState = serde_wasm_bindgen::from_value(now)?;
        let now = Now {
            running: now.running,
            speed: now.speed,
            real_speed: now.real_speed,
        };
        let problem = RefCell::new(None);
        let place = |name: &str| -> Result<Option<Place>, JsValue> {
            let found = find.call1(&JsValue::NULL, &name.into())?;
            let found: Option<Spot> = serde_wasm_bindgen::from_value(found)?;
            Ok(found.map(|Spot { first, last, bank }| Place { first, last, bank }))
        };
        let done = self.0.look(machine, debugger, now, |name| {
            place(name).unwrap_or_else(|thrown| {
                problem.replace(Some(thrown));
                None
            })
        });
        match problem.into_inner() {
            Some(thrown) => Err(thrown),
            None => Ok(done),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NowState {
    running: bool,
    speed: u32,
    real_speed: u32,
}

#[derive(Deserialize)]
struct Spot {
    first: u16,
    last: u16,
    bank: Option<u16>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LessonState<'a> {
    id: &'a str,
    title: &'a str,
    program: &'a str,
    view: &'a str,
    minutes: u32,
    starts_paused: bool,
    intro: Vec<Vec<SpanState<'a>>>,
    steps: Vec<StepState<'a>>,
}

#[derive(Serialize)]
struct StepState<'a> {
    title: &'a str,
    task: Vec<Vec<SpanState<'a>>>,
    show: &'a [String],
    commands: &'a [String],
    done: Vec<String>,
    hints: Vec<Vec<SpanState<'a>>>,
    waits: bool,
    after: Vec<Vec<SpanState<'a>>>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum SpanState<'a> {
    Words { text: &'a str },
    Bold { text: &'a str },
    Code { text: &'a str },
    Link { text: &'a str, to: &'a str },
}

fn paragraphs(all: &[Paragraph]) -> Vec<Vec<SpanState<'_>>> {
    all.iter()
        .map(|it| it.iter().map(SpanState::from).collect())
        .collect()
}

impl<'a> From<&'a Span> for SpanState<'a> {
    fn from(span: &'a Span) -> Self {
        match span {
            Span::Words(text) => Self::Words { text },
            Span::Bold(text) => Self::Bold { text },
            Span::Code(text) => Self::Code { text },
            Span::Link { text, to } => Self::Link { text, to },
        }
    }
}

impl<'a> From<&'a Step> for StepState<'a> {
    fn from(step: &'a Step) -> Self {
        Self {
            title: &step.title,
            task: paragraphs(&step.task),
            show: &step.show,
            commands: &step.commands,
            done: step.done.iter().map(ToString::to_string).collect(),
            hints: paragraphs(&step.hints),
            waits: step.waits,
            after: paragraphs(&step.after),
        }
    }
}

impl<'a> From<&'a Lesson> for LessonState<'a> {
    fn from(lesson: &'a Lesson) -> Self {
        Self {
            id: &lesson.id,
            title: &lesson.title,
            program: &lesson.program,
            view: &lesson.view,
            minutes: lesson.minutes,
            starts_paused: lesson.starts_paused,
            intro: paragraphs(&lesson.intro),
            steps: lesson.steps.iter().map(StepState::from).collect(),
        }
    }
}
