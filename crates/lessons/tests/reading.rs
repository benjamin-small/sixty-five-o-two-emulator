//! Reading lessons from text.

use emu6502_lessons::{Check, Lesson, Span};

const FILE: &str = "\
# Count to three

```lesson
id: count-to-three
program: counter
view: split
minutes: 5
start: paused
```

It counts. You can
stop it.

Really.

## Stop it

Press **Pause**, and look at `count`.
Or read [the guide](../../docs/cli.md).

```step
show: run, screen
do: pause
done: paused
done: count < 3
hint: It is at the top.
hint: It is *red*.
```

It stopped.

## Wait

Press **Resume**.

```step
do: break count if 'x = 3'
do: continue
done: running
waits: yes
```
";

#[test]
fn a_lesson_has_all_that_its_text_says() {
    let lesson = Lesson::read(FILE).unwrap();
    assert_eq!(lesson.title, "Count to three");
    assert_eq!(lesson.id, "count-to-three");
    assert_eq!(lesson.program, "counter");
    assert_eq!(lesson.view, "split");
    assert_eq!(lesson.minutes, 5);
    assert!(lesson.starts_paused);
    let words = |text: &str| Span::Words(text.into());
    assert_eq!(
        lesson.intro,
        [
            vec![words("It counts. You can stop it.")],
            vec![words("Really.")]
        ]
    );

    let [stop, wait] = &lesson.steps[..] else {
        panic!("{:?}", lesson.steps);
    };
    assert_eq!(stop.title, "Stop it");
    assert_eq!(
        stop.task,
        [vec![
            words("Press "),
            Span::Bold("Pause".into()),
            words(", and look at "),
            Span::Code("count".into()),
            words(". Or read "),
            Span::Link {
                text: "the guide".into(),
                to: "../../docs/cli.md".into()
            },
            words("."),
        ]]
    );
    assert_eq!(stop.show, ["run", "screen"]);
    assert_eq!(stop.commands, ["pause"]);
    let count = Check::Is {
        condition: "count < 3".into(),
        by_hand: false,
    };
    assert_eq!(stop.done, [Check::Paused, count]);
    assert_eq!(stop.hints.len(), 2);
    assert_eq!(stop.hints[1], [words("It is *red*.")]);
    assert_eq!(stop.after, [vec![words("It stopped.")]]);
    assert!(!stop.waits);

    assert_eq!(wait.commands, ["break count if 'x = 3'", "continue"]);
    assert!(wait.waits && wait.after.is_empty() && wait.show.is_empty());
}

#[test]
fn a_lesson_begins_running_unless_it_says_otherwise() {
    let text = FILE.replace("start: paused\n", "");
    assert!(!Lesson::read(&text).unwrap().starts_paused);
}

#[test]
fn line_endings_from_windows_read_the_same() {
    assert_eq!(
        Lesson::read(&FILE.replace('\n', "\r\n")),
        Lesson::read(FILE)
    );
}

#[test]
fn marks_without_a_partner_and_html_are_only_words() {
    let text = FILE.replace("It stopped.", "2 ** 3, a ` and [x] (y) <b>no</b> [z](");
    let lesson = Lesson::read(&text).unwrap();
    let after = Span::Words("2 ** 3, a ` and [x] (y) <b>no</b> [z](".into());
    assert_eq!(lesson.steps[0].after, [[after]]);
}

/// What a mistake is reported as: its line, and what is wrong.
fn problem(from: &str, to: &str) -> String {
    let text = FILE.replacen(from, to, 1);
    assert_ne!(text, FILE, "{from} isn't there");
    Lesson::read(&text).unwrap_err().to_string()
}

#[test]
fn a_mistake_names_its_line() {
    let cases = [
        (
            "# Count to three\n",
            "\n",
            "line 1: a lesson begins with # and its title",
        ),
        (
            "```lesson",
            "```lessn",
            "line 3: a lesson needs a ```lesson block under its title",
        ),
        ("id: count-to-three\n", "", "line 3: the lesson has no id"),
        (
            "program: counter\n",
            "",
            "line 3: the lesson has no program",
        ),
        ("view: split\n", "", "line 3: the lesson has no view"),
        (
            "minutes: 5",
            "minutes: five",
            "line 7: \"five\" isn't a number of minutes",
        ),
        (
            "start: paused",
            "start: later",
            "line 8: a lesson can start running or paused, not \"later\"",
        ),
        ("view: ", "veiw: ", "line 6: a lesson has no line \"veiw\""),
        (
            "view: split",
            "view split",
            "line 6: \"view split\" isn't a name, a colon and a value",
        ),
        (
            "```step\nshow",
            "show",
            "line 16: Stop it needs a ```step block",
        ),
        (
            "done: paused\ndone: count < 3\n",
            "",
            "line 16: Stop it doesn't say how to know that it is done",
        ),
        (
            "do: pause\n",
            "",
            "line 16: Stop it has no command that does it",
        ),
        (
            "hint: It is at",
            "hnt: It is at",
            "line 26: a step has no line \"hnt\"",
        ),
        (
            "done: paused",
            "done: pausd",
            "line 24: there is no check \"pausd\"",
        ),
        (
            "count < 3",
            "count < 300",
            "line 25: '300' is not a hexadecimal number from 00 to FF",
        ),
        ("waits: yes", "waits: no", "line 40: waits can only be yes"),
        (
            "Press **Pause**, and look at `count`.\nOr read [the guide](../../docs/cli.md).\n",
            "",
            "line 16: Stop it doesn't say what to do",
        ),
        (
            "waits: yes\n```",
            "waits: yes",
            "line 36: the ```step block never ends",
        ),
        (
            "Really.",
            "```step\ndo: x\n```",
            "line 14: a step begins with ## and its title",
        ),
        (
            "It stopped.",
            "```step\ndo: x\ndone: paused\n```",
            "line 30: Stop it already has a ```step block",
        ),
    ];
    for (from, to, expected) in cases {
        assert_eq!(problem(from, to), expected, "{from} to {to}");
    }
    let (start, _) = FILE.split_once("## Stop it").unwrap();
    let error = Lesson::read(start).unwrap_err().to_string();
    assert_eq!(
        error,
        "line 15: a lesson needs at least one step, which begins with ##"
    );
}

/// One of each kind of check.
const CHECKS: [&str; 17] = [
    "lives = 9",
    "by hand lives = 9",
    "running",
    "paused",
    "paused at take_turnip",
    "paused in take_turnip",
    "paused for cheeks",
    "waiting at take_turnip",
    "not waiting at take_turnip",
    "stepped 3",
    "ticked 4",
    "went back",
    "speed under 40000",
    "speed over 3000",
    "speed real",
    "bank at 8000 = 3",
    "bank at 8000 changed",
];

#[test]
fn every_check_reads_back_as_it_was_written() {
    let mut kinds = Vec::new();
    for text in CHECKS {
        let check: Check = text.parse().unwrap();
        assert_eq!(check.to_string(), text);
        kinds.push(std::mem::discriminant(&check));
    }
    kinds.dedup();
    // The first two are one kind.
    assert_eq!(kinds.len(), CHECKS.len() - 1);
}

#[test]
fn a_check_that_makes_no_sense_says_why() {
    for (text, expected) in [
        ("paused at", "there is no check \"paused at\""),
        ("paused at two words", "\"two words\" isn't a name"),
        ("stepped twice", "\"twice\" isn't a number above 0"),
        ("stepped 0", "\"0\" isn't a number above 0"),
        ("speed under ten", "\"ten\" isn't a number above 0"),
        ("speed over 0", "\"0\" isn't a number above 0"),
        (
            "bank at 8000",
            "a bank is checked with = and its number, or changed",
        ),
        (
            "bank at potato = 3",
            "\"potato\" isn't a hexadecimal address",
        ),
        ("bank at 8000 = x", "\"x\" isn't the number of a bank"),
        (
            "two words = 3",
            "'two words' is not a register, a flag or an address",
        ),
        ("z = 2", "a flag can only be 0 or 1"),
        ("by hand", "there is no check \"by hand\""),
    ] {
        let error = text.parse::<Check>().unwrap_err().to_string();
        assert_eq!(error, expected, "{text}");
    }
}

/// The guide to writing lessons lists the checks there are, and no others.
#[test]
fn the_guide_has_every_check() {
    let guide = include_str!("../../../docs/lessons.md");
    let (_, table) = guide.split_once("| Check | True when |").unwrap();
    let rows = table
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with('|'));
    let listed: Vec<&str> = rows
        .flat_map(|row| row.split('|').nth(1).unwrap().split('`').skip(1).step_by(2))
        .collect();
    let kind = |text: &str| {
        let check: Check = text
            .parse()
            .unwrap_or_else(|error| panic!("{text}: {error}"));
        std::mem::discriminant(&check)
    };
    for text in CHECKS {
        assert!(listed.iter().any(|it| kind(it) == kind(text)), "{text}");
    }
    assert!(listed.iter().any(|it| it.starts_with("by hand ")));
}
