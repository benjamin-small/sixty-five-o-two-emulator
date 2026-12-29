//! Night Train, driven by controller and checked against its rules. The tests look
//! at the game's own variables by name, and sometimes change them to set a scene.

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::{Buttons, Nes};
use emu6502_roms::NIGHT_TRAIN;

// From the game's variables.inc and line.s
const TITLE: u8 = 0;
const DRIVING: u8 = 1;
const ENDED: u8 = 2;
const STOPS: u8 = 6;
const FIRST_STOP: u16 = 256;

struct Game(Nes);

impl Game {
    fn title() -> Self {
        let mut game = Self(Nes::new(Cartridge::from_file(NIGHT_TRAIN.file).unwrap()));
        game.until("the title", |game| game.get("showing") == 1);
        game
    }

    /// At the first station, with the doors open.
    fn started() -> Self {
        let mut game = Self::title();
        game.0.controller1.buttons.start = true;
        game.frames(3);
        game.0.controller1.buttons.start = false;
        game.until("a new game", |game| {
            game.get("mode") == DRIVING && game.get("showing") == 1
        });
        game
    }

    fn at(name: &str) -> u16 {
        NIGHT_TRAIN
            .address_of(name)
            .unwrap_or_else(|| panic!("nothing is called {name}"))
    }

    fn get(&self, name: &str) -> u8 {
        self.0.peek(Self::at(name))
    }

    fn get_2(&self, name: &str) -> u16 {
        u16::from_le_bytes([self.get(name), self.0.peek(Self::at(name) + 1)])
    }

    fn set(&mut self, name: &str, value: u8) {
        self.0.poke(Self::at(name), value);
    }

    fn table(&self, name: &str, index: u8) -> u8 {
        self.0.peek(Self::at(name) + index as u16)
    }

    /// Put the train this many pixels before the next stop, or after it.
    fn put_before_stop(&mut self, pixels: i16) {
        let stop = self.table("stop_at", self.get("next_stop")) as u16 * 512 + FIRST_STOP;
        let [low, high] = stop.wrapping_add_signed(-pixels).to_le_bytes();
        self.set("position", low);
        self.0.poke(Self::at("position") + 1, high);
    }

    fn frame(&mut self) {
        let frame = self.0.ppu.frame;
        while self.0.ppu.frame == frame {
            self.0.tick();
        }
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.frame();
        }
    }

    fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..1_500 {
            if done(self) {
                return;
            }
            self.frame();
        }
        panic!("25 seconds went by without {what}");
    }

    /// Set off from a station, and let the button go.
    fn leave(&mut self) {
        self.0.controller1.buttons.a = true;
        self.until("leaving", |game| game.get("doors") == 0);
        self.0.controller1.buttons = Buttons::default();
        self.frame();
    }

    /// The text in one of the sky's rows, from the video chip's memory.
    fn sky(&self, row: u16) -> String {
        let tiles = (0..32).map(|column| {
            let address = 0x2020 + row * 32 + column;
            self.0.ppu.peek_memory(&self.0.cartridge, address)
        });
        let text = tiles.map(|tile| match tile {
            0 => ' ',
            1..=26 => (b'A' + tile - 1) as char,
            27..=36 => (b'0' + tile - 27) as char,
            37 => ':',
            _ => '?',
        });
        text.collect::<String>().trim().to_string()
    }
}

#[test]
fn it_goes_and_stops() {
    let mut game = Game::started();
    game.leave();
    let start = game.get_2("position");
    game.0.controller1.buttons.right = true;
    game.frames(400);
    assert_eq!((game.get("speed"), game.get("speed_part")), (4, 0));
    assert!(game.get_2("position") > start + 700);
    game.0.controller1.buttons = Buttons::default();
    game.frames(60);
    assert_eq!(game.get("speed"), 3, "it rolls on");
    game.0.controller1.buttons.b = true;
    game.frames(130);
    assert_eq!((game.get("speed"), game.get("speed_part")), (0, 0));
}

/// What the cartridge is for: each part of the picture has its own speed.
#[test]
fn hills_trees_and_track_move_at_their_own_speeds() {
    let mut game = Game::started();
    game.leave();
    game.set("speed", 4);
    // Every place the picture is looked at from: which line, and how far across
    let looks = |game: &mut Game| {
        let mut looks = Vec::new();
        let (frame, mut first) = (game.0.ppu.frame, true);
        let mut across = 0u16;
        while game.0.ppu.frame == frame {
            let done = game.0.tick();
            if !done.is_write || done.address & 0xF000 != 0x2000 {
                continue;
            }
            match done.address {
                0x2005 if first => {
                    across = done.value as u16;
                    first = false;
                }
                0x2005 => first = true,
                0x2000 if game.0.ppu.line < 240 => {
                    looks.push((game.0.ppu.line, across + (done.value as u16 & 1) * 256));
                }
                _ => {}
            }
        }
        looks
    };
    game.frame();
    let before = looks(&mut game);
    game.0.controller1.buttons.a = true;
    for _ in 0..63 {
        assert_eq!(looks(&mut game).len(), 4);
    }
    let after = looks(&mut game);
    let lines: Vec<_> = before.iter().map(|look| look.0).collect();
    for (line, part) in lines.iter().zip([64u16, 96, 128, 176]) {
        // Settled before the part begins, and after the one above has ended
        assert!((part - 2..part).contains(line), "{lines:?}");
    }
    let moved = before.iter().zip(&after);
    let moved: Vec<_> = moved.map(|(a, b)| (b.1 + 512 - a.1) % 512).collect();
    let near = |moved: u16, wanted: u16| assert!(moved.abs_diff(wanted) <= 4, "{moved}");
    near(moved[0], 64 * 4 / 8);
    near(moved[1], 64 * 4 / 2);
    assert_eq!(moved[2], 0, "the train stays where it is");
    near(moved[3], 64 * 4);
}

#[test]
fn the_wheels_turn_by_switching_banks() {
    let mut game = Game::started();
    game.leave();
    game.set("speed", 1);
    game.0.controller1.buttons.a = true;
    let mut banks = Vec::new();
    for _ in 0..80 {
        game.frame();
        banks.push(game.0.cartridge.picture_windows()[3].bank);
    }
    banks.dedup();
    assert!(banks.len() >= 8, "{banks:?}");
    for pair in banks.windows(2) {
        assert_eq!(pair[1], if pair[0] == 10 { 3 } else { pair[0] + 1 });
    }
}

#[test]
fn people_get_on_when_the_train_stops_by_them() {
    let mut game = Game::started();
    assert_eq!(game.get("riders"), 0);
    game.until("everyone aboard", |game| game.get("people_left") == 0);
    let first = game.table("stop_people", 0);
    assert_eq!(game.get("riders"), first);
    game.leave();
    assert_eq!(game.get("next_stop"), 1);
    // They are waiting before it comes into view.
    game.put_before_stop(400);
    game.frames(3);
    assert_eq!(game.get("people_stop"), 1);
    // Almost there is near enough.
    game.set("speed", 0);
    game.set("speed_part", 0);
    game.put_before_stop(24);
    game.until("the doors", |game| game.get("doors") == 1);
    game.until("everyone aboard", |game| game.get("people_left") == 0);
    assert_eq!(game.get("riders"), first + game.table("stop_people", 1));
}

#[test]
fn stopping_somewhere_else_opens_no_doors() {
    for pixels in [25, -25, 200] {
        let mut game = Game::started();
        game.leave();
        game.set("speed", 0);
        game.set("speed_part", 0);
        game.put_before_stop(pixels);
        game.frames(30);
        assert_eq!(game.get("doors"), 0, "{pixels} pixels away");
        assert_eq!(game.get("next_stop"), 1);
    }
}

#[test]
fn going_too_far_leaves_them_behind() {
    let mut game = Game::started();
    game.leave();
    let riders = game.get("riders");
    game.put_before_stop(200);
    game.set("speed", 4);
    game.0.controller1.buttons.a = true;
    game.until("the next stop", |game| game.get("next_stop") == 2);
    assert_eq!(game.get("riders"), riders);
    game.frames(6);
    assert_eq!(game.sky(4), "TOO FAR TO STOP");
    // They are still on the platform until it is out of sight.
    assert_eq!(game.get("people_stop"), 1);
    game.until("others", |game| game.get("people_stop") == 2);
}

#[test]
fn a_late_train_is_not_on_time() {
    for (minutes_late, on_time) in [(0, 2), (1, 1)] {
        let mut game = Game::started();
        game.leave();
        game.set("minutes", game.table("stop_time", 1) + minutes_late);
        game.set("second", 0);
        game.set("speed", 0);
        game.set("speed_part", 0);
        game.put_before_stop(0);
        game.until("the doors", |game| game.get("doors") == 1);
        assert_eq!(game.get("on_time"), on_time);
        game.frames(6);
        let message = ["LATE", "RIGHT ON TIME"][on_time as usize - 1];
        assert_eq!(game.sky(4), message);
    }
}

/// The title's own driver is as good as anyone: all stops, on time, everyone aboard.
/// This is also what shows that the timetable can be kept.
#[test]
fn it_drives_itself() {
    let mut game = Game::title();
    let everyone: u8 = (0..STOPS).map(|stop| game.table("stop_people", stop)).sum();
    for stop in 1..STOPS {
        game.until("the next station", |game| {
            game.get("next_stop") == stop && game.get("doors") == 1
        });
        assert_eq!(game.get("on_time"), stop + 1);
    }
    assert_eq!(game.get("riders"), everyone);
    assert_eq!(everyone, 23, "the tally's text says how many there are");
    assert_eq!(game.get("mode"), TITLE);
    game.until("it to start again", |game| game.get("next_stop") == 0);
}

#[test]
fn the_end_of_the_line() {
    let mut game = Game::started();
    game.leave();
    game.set("next_stop", STOPS - 1);
    game.set("people", 0);
    game.set("riders", 17);
    game.set("on_time", 4);
    game.set("speed", 0);
    game.set("speed_part", 0);
    game.put_before_stop(0);
    game.until("the end", |game| game.get("mode") == ENDED);
    game.frames(6);
    assert_eq!(game.sky(1), "THE END OF THE LINE");
    assert_eq!(game.sky(2), "RIDERS  17 OF 23");
    assert!(game.sky(3).starts_with("ON TIME "), "{}", game.sky(3));
    game.0.controller1.buttons.start = true;
    game.until("another game", |game| {
        game.get("mode") == DRIVING && game.get("on_time") == 1
    });
}

/// The ground is drawn a column at a time, just before it is seen.
#[test]
fn the_ground_is_always_there() {
    let mut game = Game::title();
    for _ in 0..1_000 {
        game.frame();
        let first_unseen = (game.get_2("position") + 255) / 8 + 1;
        let drawn = game.get_2("column");
        assert!(drawn > first_unseen, "{drawn} of {first_unseen}");
        assert!(
            drawn <= first_unseen + 8,
            "that would replace what is in view"
        );
    }
}

/// Everything sent to the video chip has to be sent while it isn't drawing.
#[test]
fn never_disturbs_the_picture() {
    let mut game = Game::title();
    for _ in 0..60 * 20 * 29_780 / 4 {
        let done = game.0.tick();
        if done.is_write && matches!(done.address, 0x2006 | 0x2007) {
            let ppu = &game.0.ppu;
            let drawing = ppu.mask & 0b11000 != 0 && ppu.line < 240;
            assert!(!drawing, "line {} at cycle {}", ppu.line, done.cycle);
        }
    }
    assert!(!game.0.unsupported.sound);
}
