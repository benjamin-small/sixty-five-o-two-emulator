//! What the C64's video chip has been doing: each cycle of a line, and where it
//! showed sprites.

use emu6502_c64::{LineCycle, Purpose, SpriteShown, VideoRead, C64, CYCLES_PER_LINE};
use emu6502_machine::{FlatMachine, Machine};
use emu6502_nes::Nes;
use serde_json::{json, Value};

/// A machine whose video chip may keep records of what it did.
pub trait Video: Machine {
    /// The line being drawn, as text.
    fn line(&self) -> Option<String> {
        None
    }

    /// The sprites in the picture, as text.
    fn sprites(&self) -> Option<String> {
        None
    }

    /// What the chip did on the last cycle, as JSON.
    fn last_cycle(&self) -> Option<Value> {
        None
    }
}

impl Video for FlatMachine {}
impl Video for Nes {}
impl Video for C64 {
    fn line(&self) -> Option<String> {
        let (line, now) = (self.vic.line, self.vic.cycle);
        let after = match now {
            CYCLES_PER_LINE => String::new(),
            _ => format!(" Cycles after {now} are from the line before."),
        };
        let mut lines = vec![
            format!("Line {line}, cycle {now} of {CYCLES_PER_LINE}.{after}"),
            row("Cycles", "First half", "Second half", "Processor"),
        ];
        let numbered: Vec<(u8, &LineCycle)> = (1..).zip(&self.vic.line_cycles).collect();
        // Cycles that do the same kind of thing go together.
        let together = |&(one, a): &(u8, &LineCycle), &(two, b): &(u8, &LineCycle)| {
            let kind = |read: &VideoRead| (read.purpose, read.sprite);
            let kinds = |it: &LineCycle| (kind(&it.first), it.second.as_ref().map(kind), it.waited);
            kinds(a) == kinds(b) && (one <= now) == (two <= now)
        };
        for group in numbered.chunk_by(together) {
            let (first, last) = (group[0], group[group.len() - 1]);
            let half = |read: fn(&LineCycle) -> Option<VideoRead>| {
                first_and_last(read(first.1), read(last.1)).unwrap_or_default()
            };
            lines.push(row(
                &range(first.0.to_string(), last.0.to_string()),
                &half(|it| Some(it.first)),
                &half(|it| it.second),
                if first.1.waited { "waits" } else { "" },
            ));
        }
        Some(lines.join("\n"))
    }

    fn sprites(&self) -> Option<String> {
        let shown: Vec<String> = self.vic.sprites_in_picture().map(describe).collect();
        if shown.is_empty() {
            return Some("There are no sprites in the picture.".into());
        }
        let heading = "  Sprite    X     Line  Shape  Looks";
        Some(format!("{heading}\n{}", shown.join("\n")))
    }

    fn last_cycle(&self) -> Option<Value> {
        let cycle = self.vic.line_cycles.get(self.vic.cycle as usize - 1)?;
        let read = |read: &VideoRead| {
            json!({
                "purpose": name(read.purpose),
                "sprite": read.sprite,
                "address": read.address,
                "value": read.value,
            })
        };
        Some(json!({
            "line": self.vic.line,
            "cycle": self.vic.cycle,
            "first": read(&cycle.first),
            "second": cycle.second.as_ref().map(read),
            "asked_to_wait": cycle.asked_to_wait,
            "waited": cycle.waited,
        }))
    }
}

fn row(cycles: &str, first: &str, second: &str, processor: &str) -> String {
    let row = format!("  {cycles:<6}  {first:<41}  {second:<39}  {processor}");
    row.trim_end().into()
}

/// Where a group of cycles read, and why. The dots of characters are all over the
/// place, but the rest come one after another.
fn first_and_last(first: Option<VideoRead>, last: Option<VideoRead>) -> Option<String> {
    let (first, last) = (first?, last?);
    let addresses = if first.purpose == Purpose::Dots && first.address != last.address {
        "various".into()
    } else {
        range(
            format!("{:04X}", first.address),
            format!("{:04X}", last.address),
        )
    };
    Some(format!("{addresses:<9}  {}", first.describe()))
}

/// `11-15`, or just `58` for a single one.
fn range(first: String, last: String) -> String {
    if first == last {
        first
    } else {
        format!("{first}-{last}")
    }
}

/// The name used in JSON.
fn name(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::Nothing => "nothing",
        Purpose::Refresh => "refresh",
        Purpose::Character => "character",
        Purpose::BitmapColors => "bitmap_colors",
        Purpose::Dots => "dots",
        Purpose::SpritePointer => "sprite_pointer",
        Purpose::SpriteShape => "sprite_shape",
    }
}

fn describe(shown: &SpriteShown) -> String {
    let [own, shared, other] = shown.colors;
    let mut looks = vec![if shown.multicolor {
        format!("colors {own}, {shared} and {other}")
    } else {
        format!("color {own}")
    }];
    let touched = (0..8).filter(|number| shown.touched_sprites >> number & 1 != 0);
    let mut touched: Vec<String> = touched.map(|number| format!("sprite {number}")).collect();
    if shown.touched_picture {
        touched.push("the picture".into());
    }
    let touches = format!("touching {}", touched.join(" and "));
    for (is_so, text) in [
        (shown.wide, "wide"),
        (shown.tall, "tall"),
        (shown.behind, "behind the picture"),
        (!touched.is_empty(), touches.as_str()),
        (shown.changed, "changed partway down"),
        (!shown.seen, "not in sight"),
    ] {
        if is_so {
            looks.push(text.into());
        }
    }
    format!(
        "  {:<6}  {:>3}   {:>3}   {:04X}   {}",
        shown.number,
        shown.x,
        shown.line,
        shown.address,
        looks.join(", ")
    )
}
