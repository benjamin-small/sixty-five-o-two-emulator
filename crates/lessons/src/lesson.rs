//! Reading a lesson from its file.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::text::spans;
use crate::{Check, Paragraph, TextError};

/// Our lessons in the order to take them: each file's name, and what is in it.
pub const TEXTS: [(&str, &str); 1] = [("stop-a-game.md", include_str!("../text/stop-a-game.md"))];

/// Something to do on a running machine, in steps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lesson {
    /// What to call it in an address or a file.
    pub id: String,
    /// What to call it in front of people.
    pub title: String,
    /// The id of the program it is about.
    pub program: String,
    /// The app's view to take it in.
    pub view: String,
    /// About how long it takes.
    pub minutes: u32,
    /// Whether the program waits for the first step, or is already running.
    pub starts_paused: bool,
    /// What to say before the first step.
    pub intro: Vec<Paragraph>,
    /// What to do, in order.
    pub steps: Vec<Step>,
}

/// One thing to do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    /// Its heading.
    pub title: String,
    /// What to do.
    pub task: Vec<Paragraph>,
    /// What it is about, by the app's names for things. The first matters most.
    pub show: Vec<String>,
    /// Commands for a debugger that do it, in order.
    pub commands: Vec<String>,
    /// What has to be so, all at the same time.
    pub done: Vec<Check>,
    /// More help, to give one at a time to those who ask.
    pub hints: Vec<Paragraph>,
    /// Whether letting the program run is all there is to do.
    pub waits: bool,
    /// What to say once it is done.
    pub after: Vec<Paragraph>,
}

fn error<T>(line: usize, problem: impl Into<String>) -> Result<T, TextError> {
    let problem = problem.into();
    Err(TextError { line, problem })
}

/// What begins the block of a step.
const STEP: &str = "```step";

/// The lines of a file that are left to read, each with its number.
struct Lines<'a> {
    rest: core::iter::Peekable<core::iter::Enumerate<core::str::Lines<'a>>>,
    /// The number of the last one that was read.
    at: usize,
}

impl<'a> Lines<'a> {
    fn next(&mut self) -> Option<&'a str> {
        let (index, line) = self.rest.next()?;
        self.at = index + 1;
        Some(line)
    }

    fn peek(&mut self) -> Option<&'a str> {
        self.rest.peek().map(|(_, line)| *line)
    }

    /// Paragraphs, up to a heading or a line that begins the block.
    fn paragraphs(&mut self, block: &str) -> Vec<Paragraph> {
        let mut all = Vec::new();
        let mut text = String::new();
        while let Some(line) = self.peek() {
            let ends = line.starts_with("## ") || line == block;
            if !ends && !line.trim().is_empty() {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(line.trim());
            } else if !text.is_empty() {
                all.push(spans(&text));
                text.clear();
            }
            if ends {
                return all;
            }
            self.next();
        }
        if !text.is_empty() {
            all.push(spans(&text));
        }
        all
    }

    /// Each `name: value` in a block, if the next line begins one.
    fn block(&mut self, start: &str) -> Result<Option<Vec<Fact<'a>>>, TextError> {
        if self.peek() != Some(start) {
            return Ok(None);
        }
        self.next();
        let began = self.at;
        let mut facts = Vec::new();
        while let Some(line) = self.next() {
            if line == "```" {
                return Ok(Some(facts));
            }
            let Some((name, value)) = line.split_once(": ") else {
                return error(
                    self.at,
                    format!("\"{line}\" isn't a name, a colon and a value"),
                );
            };
            let value = value.trim();
            let line = self.at;
            facts.push(Fact { line, name, value });
        }
        error(began, format!("the {start} block never ends"))
    }
}

/// One line of a block.
struct Fact<'a> {
    line: usize,
    name: &'a str,
    value: &'a str,
}

impl Lesson {
    /// Read one from text. An error says which line is wrong, and why.
    pub fn read(text: &str) -> Result<Self, TextError> {
        let mut lines = Lines {
            rest: text.lines().enumerate().peekable(),
            at: 1,
        };
        let Some(title) = lines.next().and_then(|line| line.strip_prefix("# ")) else {
            return error(1, "a lesson begins with # and its title");
        };
        while lines.peek().is_some_and(|line| line.trim().is_empty()) {
            lines.next();
        }
        let starts = lines.at + 1;
        let Some(facts) = lines.block("```lesson")? else {
            return error(starts, "a lesson needs a ```lesson block under its title");
        };
        let mut lesson = Self {
            title: title.trim().to_owned(),
            ..Self::default()
        };
        for fact in facts {
            lesson.take(&fact)?;
        }
        for (name, value) in [
            ("id", &lesson.id),
            ("program", &lesson.program),
            ("view", &lesson.view),
        ] {
            if value.is_empty() {
                return error(starts, format!("the lesson has no {name}"));
            }
        }

        lesson.intro = lines.paragraphs(STEP);
        while let Some(heading) = lines.next() {
            let Some(title) = heading.strip_prefix("## ") else {
                return error(lines.at, "a step begins with ## and its title");
            };
            lesson.steps.push(Step::read(title.trim(), &mut lines)?);
        }
        if lesson.steps.is_empty() {
            return error(
                lines.at,
                "a lesson needs at least one step, which begins with ##",
            );
        }
        Ok(lesson)
    }

    /// The lessons in this crate, in the order to take them.
    pub fn ours() -> Vec<Self> {
        let read = |(name, text): (&str, &str)| match Self::read(text) {
            Ok(lesson) => lesson,
            // A test reads them all.
            Err(problem) => unreachable!("{name}: {problem}"),
        };
        TEXTS.into_iter().map(read).collect()
    }

    fn take(&mut self, &Fact { line, name, value }: &Fact<'_>) -> Result<(), TextError> {
        match name {
            "id" => self.id = value.to_owned(),
            "program" => self.program = value.to_owned(),
            "view" => self.view = value.to_owned(),
            "minutes" => match value.parse() {
                Ok(minutes) => self.minutes = minutes,
                Err(_) => return error(line, format!("\"{value}\" isn't a number of minutes")),
            },
            "start" => match value {
                "paused" => self.starts_paused = true,
                "running" => self.starts_paused = false,
                _ => {
                    return error(
                        line,
                        format!("a lesson can start running or paused, not \"{value}\""),
                    )
                }
            },
            _ => return error(line, format!("a lesson has no line \"{name}\"")),
        }
        Ok(())
    }
}

impl Step {
    /// Read what is under a heading, up to the next one.
    fn read(title: &str, lines: &mut Lines<'_>) -> Result<Self, TextError> {
        let at = lines.at;
        let mut step = Self {
            title: title.to_owned(),
            task: lines.paragraphs(STEP),
            ..Self::default()
        };
        let Some(facts) = lines.block(STEP)? else {
            return error(at, format!("{title} needs a ```step block"));
        };
        for fact in facts {
            step.take(&fact)?;
        }
        step.after = lines.paragraphs(STEP);
        if lines.peek() == Some(STEP) {
            lines.next();
            return error(lines.at, format!("{title} already has a ```step block"));
        }
        let missing = if step.task.is_empty() {
            "doesn't say what to do"
        } else if step.commands.is_empty() {
            "has no command that does it"
        } else if step.done.is_empty() {
            "doesn't say how to know that it is done"
        } else {
            return Ok(step);
        };
        error(at, format!("{title} {missing}"))
    }

    fn take(&mut self, &Fact { line, name, value }: &Fact<'_>) -> Result<(), TextError> {
        match name {
            "show" => self.show = value.split(',').map(|it| it.trim().to_owned()).collect(),
            "do" => self.commands.push(value.to_owned()),
            "done" => match value.parse() {
                Ok(check) => self.done.push(check),
                Err(problem) => return error(line, format!("{problem}")),
            },
            "hint" => self.hints.push(spans(value)),
            "waits" if value == "yes" => self.waits = true,
            "waits" => return error(line, "waits can only be yes"),
            _ => return error(line, format!("a step has no line \"{name}\"")),
        }
        Ok(())
    }
}
