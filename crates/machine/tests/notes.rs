//! Names and comments that people give to addresses, and the file they are kept in.

use emu6502_machine::{check_name, Note, NoteKind, Notes};

const FILE: &str = "\
; Names for a game of ours
0049 raider_spot 12 ; which turnip each is after
10f3 move_raider code

$10F8 ; the first one is the leader; it turns last
3:8123 turn
C000
";

fn read(text: &str) -> Notes {
    Notes::parse(text).unwrap()
}

fn problem(text: &str) -> String {
    Notes::parse(text).unwrap_err().to_string()
}

fn note(address: u16, name: &str) -> Note {
    Note {
        address,
        name: name.into(),
        ..Note::default()
    }
}

#[test]
fn a_file_has_an_address_a_name_what_it_is_and_a_comment() {
    // All but the last line, which says nothing about its address
    let notes = read(FILE.trim_end_matches("C000\n"));
    assert_eq!(
        notes.all,
        [
            Note {
                kind: NoteKind::Bytes(12),
                comment: "which turnip each is after".into(),
                ..note(0x0049, "raider_spot")
            },
            Note {
                kind: NoteKind::Code,
                ..note(0x10F3, "move_raider")
            },
            Note {
                comment: "the first one is the leader; it turns last".into(),
                ..note(0x10F8, "")
            },
            Note {
                bank: Some(3),
                ..note(0x8123, "turn")
            },
        ]
    );
}

#[test]
fn what_is_written_reads_back_the_same() {
    let notes = read(FILE.trim_end_matches("C000\n"));
    let text = notes.to_string();
    assert_eq!(
        text,
        "0049 raider_spot 12 ; which turnip each is after\n\
         10F3 move_raider code\n\
         10F8 ; the first one is the leader; it turns last\n\
         3:8123 turn\n"
    );
    assert_eq!(read(&text), notes);
}

#[test]
fn files_from_other_systems_read_the_same() {
    assert_eq!(read("\u{feff}0049 spot\r\n\r\n").all, [note(0x49, "spot")]);
    assert_eq!(read("").all, []);
}

/// The line, and what is wrong with it.
#[test]
fn a_mistake_says_which_line_and_why() {
    for (text, expected) in [
        (FILE, "line 7 says nothing about C000"),
        (
            "\nscore 49",
            "line 2: 'score' is not an address, such as 10F3 or 3:8123",
        ),
        (
            "12345 far",
            "line 1: '12345' is not an address, such as 10F3 or 3:8123",
        ),
        (
            "x:8000 far",
            "line 1: 'x:8000' is not an address, such as 10F3 or 3:8123",
        ),
        (
            "0049 my score",
            "line 1: 'score' should be code, or how many bytes it has. A comment comes after a ;",
        ),
        (
            "0049 score 2 3",
            "line 1: '3' should come after a ;, as a comment does",
        ),
        ("0049 score 0", "line 1: 'score' can't have 0 bytes"),
        ("0049 score 00", "line 1: 'score' can't have 0 bytes"),
        (
            "0049 sc-ore",
            "line 1: 'sc-ore' can only have letters, digits and underscores",
        ),
        ("0049 x", "line 1: 'x' is a register"),
        (
            "0049 score\n\n004A Score",
            "line 3: 'Score' is already the name of 0049",
        ),
    ] {
        assert_eq!(problem(text), expected);
    }
}

/// Each bank has names of its own, and one address can have several.
#[test]
fn what_is_in_different_banks_can_share_a_name() {
    assert_eq!(read("1:8000 turn\n2:8000 turn\n1:8000 again").all.len(), 3);
    assert_eq!(
        problem("1:8000 turn\nE000 turn"),
        "line 2: 'turn' is already the name of 1:8000"
    );
}

#[test]
fn names_have_to_be_told_apart_from_other_words() {
    for good in ["lives", "_tmp", "draw_player", "L10F3", "fade_in", "x2"] {
        assert_eq!(check_name(good), Ok(()), "{good}");
    }
    for (bad, expected) in [
        ("", "a name needs a letter"),
        ("2nd", "'2nd' has to start with a letter or an underscore"),
        (
            "a name",
            "'a name' can only have letters, digits and underscores",
        ),
        ("SP", "'SP' is a register"),
        ("z", "'z' is a flag"),
        ("face", "'face' is also the address FACE"),
        ("be", "'be' is also the address 00BE"),
        (
            &"long".repeat(11),
            "a name can have up to 40 letters, and that has 44",
        ),
    ] {
        assert_eq!(check_name(bad).unwrap_err().to_string(), expected);
    }
}

#[test]
fn what_is_at_an_address_depends_on_the_bank() {
    let notes = read("1:8000 one ; first\n2:8000 two\n0049 spot");
    assert_eq!(notes.name_at(0x8000, Some(1)), Some("one"));
    assert_eq!(notes.name_at(0x8000, Some(2)), Some("two"));
    assert_eq!(notes.name_at(0x8000, Some(3)), None);
    assert_eq!(notes.comment_at(0x8000, Some(1)), Some("first"));
    assert_eq!(notes.comment_at(0x8000, Some(2)), None);
    // What names no bank is there whichever shows.
    assert_eq!(notes.name_at(0x49, None), Some("spot"));
    assert_eq!(notes.name_at(0x49, Some(7)), Some("spot"));
}

#[test]
fn a_name_leads_to_every_place_that_has_it() {
    let notes = read("1:8000 turn\n2:9000 turn\n0049 spot");
    let places: Vec<_> = notes
        .named("TURN")
        .map(|it| (it.bank, it.address))
        .collect();
    assert_eq!(places, [(Some(1), 0x8000), (Some(2), 0x9000)]);
    assert_eq!(notes.named("none").count(), 0);
}

#[test]
fn names_and_comments_can_be_given_changed_and_taken_away() {
    let mut notes = Notes::default();
    notes.set_comment(0x10F3, None, "  one\nline\t");
    notes
        .set_name(0x10F3, None, "move_raider", NoteKind::Code)
        .unwrap();
    notes
        .set_name(0x0049, None, "spot", NoteKind::Unknown)
        .unwrap();
    // In the order of memory, and a comment is one line
    assert_eq!(
        notes.to_string(),
        "0049 spot\n10F3 move_raider code ; one line\n"
    );
    notes
        .set_name(0x10F3, None, "move_it", NoteKind::Code)
        .unwrap();
    notes.set_comment(0x10F3, None, "");
    assert_eq!(notes.to_string(), "0049 spot\n10F3 move_it code\n");
    // Its own name isn't taken by anything else.
    notes
        .set_name(0x0049, None, "Spot", NoteKind::Unknown)
        .unwrap();
    let problem = notes.set_name(0x0050, None, "spot", NoteKind::Unknown);
    assert_eq!(
        problem.unwrap_err().to_string(),
        "'spot' is already the name of 0049"
    );
    notes.set_name(0x10F3, None, "", NoteKind::Unknown).unwrap();
    assert_eq!(notes.to_string(), "0049 Spot\n");
}

/// Some programs have two names for one place, and a comment is about the place.
#[test]
fn a_comment_leaves_every_name_of_its_address() {
    let mut notes = read("13DE grow_turnip code ; old\n13DE plant_turnip code\n1400 next");
    notes.set_comment(0x13DE, None, "grows one");
    assert_eq!(
        notes.to_string(),
        "13DE grow_turnip code\n13DE plant_turnip code ; grows one\n1400 next\n"
    );
    notes.set_comment(0x13DE, None, "or two");
    assert_eq!(notes.comment_at(0x13DE, None), Some("or two"));
    notes.set_comment(0x13DE, None, "");
    assert_eq!(
        notes.to_string(),
        "13DE grow_turnip code\n13DE plant_turnip code\n1400 next\n"
    );
    // One without a name goes with its comment.
    notes.set_comment(0x1500, None, "here");
    notes.set_comment(0x1500, None, "");
    assert_eq!(notes.all.len(), 3);
}
