//! Keeper's Light, played by keyboard and checked against its rules. The tests look at the
//! game's own variables by name, and sometimes change them to set a scene.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use emu6502_pc::{Drive, Event, Key, Name, Pc, Stop};
use emu6502_roms::dos::{DosProgram, KEEPERS_LIGHT, LINK, MASM};

// From the game's rules.inc, boats.inc, beam.inc and chart.inc
const NIGHT: i16 = 0;
const MORNING: i16 = 1;
const OVER: i16 = 2;
const NIGHT_LENGTH: i16 = 3000;
const DAWN_LENGTH: i16 = 512;
const FULL_TANK: i16 = 14000;
const FARTHEST: i16 = 0x4400;
const NARROWEST: i16 = 26;
const WIDEST: i16 = 104;
const LAMP: (i16, i16) = (160, 141);
const HARBOR: (i16, i16) = (284, 148);
const EMPTY: i16 = 0;
const AFLOAT: i16 = 1;
const WRECK: i16 = 2;
const HOME: i16 = 3;
const PLACES: usize = 8;
const ROCKS: usize = 7;

/// How many turns a boat still knows the way after the light has gone.
const KNOWS: u32 = 75;
const TURNS_PER_SECOND: u64 = 50;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Boat {
    kind: i16,
    x: i16,
    y: i16,
}

#[derive(Clone)]
struct Game {
    pc: Pc,
    /// The segment that the game was loaded at.
    segment: u16,
}

impl Game {
    /// The game as it starts, playing itself, on a PC with this many instructions a second.
    fn at_speed(ticks_per_second: u64) -> Self {
        let mut pc = Pc::default();
        pc.ticks_per_second = ticks_per_second;
        pc.keyboard.is_live = true;
        let name = Name::parse(KEEPERS_LIGHT.name).unwrap();
        let loaded = pc.load(name, KEEPERS_LIGHT.file, "").unwrap();
        let segment = loaded.start.segment;
        let mut game = Self { pc, segment };
        game.turns(1);
        game
    }

    /// On a slow PC, as the rules are the same on any and tests are over sooner.
    fn demo() -> Self {
        Self::at_speed(4_000_000)
    }

    /// A real game, in its first night. No boat comes until a test asks for one.
    fn started() -> Self {
        let mut game = Self::demo();
        game.tap(Key::Space);
        assert_eq!(
            (game.get("is_demo") as u8, game.get("night_number")),
            (0, 1)
        );
        game.set("next_boat", i16::MAX);
        game
    }

    fn address(&self, name: &str) -> u32 {
        let (segment, offset) = KEEPERS_LIGHT
            .address_of(name)
            .unwrap_or_else(|| panic!("the game has no {name}"));
        (self.segment + segment) as u32 * 16 + offset as u32
    }

    fn get(&self, name: &str) -> i16 {
        self.pc.peek_word(self.address(name)) as i16
    }

    fn set(&mut self, name: &str, value: i16) {
        self.pc.poke_word(self.address(name), value as u16);
    }

    /// Whether the lamp burns.
    fn is_burning(&self) -> bool {
        self.pc.peek(self.address("lamp_on")) != 0
    }

    /// Play some turns. Stop between two, when the game is about to begin the next.
    fn turns(&mut self, count: u32) {
        let turn = self.address("turn");
        for _ in 0..count {
            self.pc.tick();
            let mut ticks = 0;
            while self.pc.next_address().linear() != turn {
                self.pc.tick();
                ticks += 1;
                assert!(ticks < 20_000_000, "no turn comes: {:?}", self.pc.stopped);
            }
        }
    }

    fn hold(&mut self, key: Key, turns: u32) {
        self.pc.press(key);
        self.turns(turns);
        self.pc.release(key);
        self.turns(2);
    }

    fn tap(&mut self, key: Key) {
        self.hold(key, 3);
    }

    fn until(&mut self, what: &str, mut done: impl FnMut(&Game) -> bool) {
        for _ in 0..4000 {
            if done(self) {
                return;
            }
            self.turns(1);
        }
        panic!("it never happened: {what}");
    }

    fn boat_address(&self, place: usize) -> u32 {
        self.address("boats") + place as u32 * 16
    }

    fn boat(&self, place: usize) -> Boat {
        let word = |at| self.pc.peek_word(self.boat_address(place) + at) as i16;
        Boat {
            kind: word(0),
            x: word(2) >> 6,
            y: word(4) >> 6,
        }
    }

    /// Put a boat somewhere, lying still.
    fn put_boat(&mut self, place: usize, x: i16, y: i16) {
        let words = [AFLOAT, x * 64, y * 64, 0, 0, 0, 0, 0];
        let address = self.boat_address(place);
        for (index, word) in words.into_iter().enumerate() {
            self.pc.poke_word(address + index as u32 * 2, word as u16);
        }
    }

    fn rocks(&self) -> Vec<(i16, i16)> {
        let table = self.address("charts") - KEEPERS_LIGHT.address_of("charts").unwrap().1 as u32
            + self.get("rocks_now") as u16 as u32;
        let word = |at| self.pc.peek_word(table + at) as i16;
        (0..ROCKS as u32)
            .map(|rock| (word(rock * 4), word(rock * 4 + 2)))
            .collect()
    }

    /// Have the lamp point at a place.
    fn point_at(&mut self, x: i16, y: i16) {
        let (across, up) = ((x - LAMP.0) as f64, (LAMP.1 - y) as f64);
        let turn = across.atan2(up) / std::f64::consts::TAU;
        self.set("beam_angle", (turn * 65536.0) as i16);
    }
}

/// How far apart two places are.
fn apart(a: (i16, i16), b: (i16, i16)) -> f64 {
    ((a.0 - b.0) as f64).hypot((a.1 - b.1) as f64)
}

fn nearest(rocks: &[(i16, i16)], x: i16, y: i16) -> f64 {
    let all = rocks.iter().map(|&rock| apart(rock, (x, y)));
    all.fold(f64::MAX, f64::min)
}

// The light

#[test]
fn the_arrow_keys_turn_the_lamp() {
    let mut game = Game::started();
    assert_eq!(game.get("beam_angle"), 0);
    game.hold(Key::Right, 25);
    let right = game.get("beam_angle");
    assert!(right > 0x0800, "{right}");
    // It takes a moment to stop, and then it stays.
    game.turns(15);
    let still = game.get("beam_angle");
    game.turns(10);
    assert_eq!(game.get("beam_angle"), still);
    game.hold(Key::Left, 80);
    assert!(game.get("beam_angle") < 0);
}

#[test]
fn both_arrow_keys_at_once_do_nothing() {
    let mut game = Game::started();
    game.pc.press(Key::Left);
    game.pc.press(Key::Right);
    game.turns(3);
    let before = game.get("beam_angle");
    game.turns(30);
    assert!((game.get("beam_angle") - before).abs() < 400);
}

#[test]
fn the_lamp_only_turns_to_the_sea() {
    let mut game = Game::started();
    game.hold(Key::Right, 150);
    assert_eq!(game.get("beam_angle"), FARTHEST);
    game.hold(Key::Left, 200);
    assert_eq!(game.get("beam_angle"), -FARTHEST);
}

#[test]
fn a_narrow_beam_goes_further_and_takes_more_oil() {
    let mut game = Game::started();
    let used = |key: Key| {
        let mut game = game.clone();
        game.hold(key, 100);
        let (spread, reach) = (game.get("beam_spread"), game.get("beam_reach"));
        let before = game.get("oil");
        game.turns(100);
        (spread, reach, before - game.get("oil"))
    };
    let (narrow, wide) = (used(Key::Up), used(Key::Down));
    assert_eq!((narrow.0, wide.0), (NARROWEST, WIDEST));
    assert!(narrow.1 > wide.1 + 80, "{narrow:?} {wide:?}");
    assert!(narrow.2 > wide.2 * 4, "{narrow:?} {wide:?}");
    // Wide lasts the whole night, and narrow doesn't.
    assert!(wide.2 as i32 * NIGHT_LENGTH as i32 / 100 < FULL_TANK as i32);
    assert!(narrow.2 as i32 * NIGHT_LENGTH as i32 / 100 > FULL_TANK as i32);
    game.turns(1);
}

#[test]
fn without_oil_it_is_dark() {
    let mut game = Game::started();
    game.put_boat(0, 160, 100);
    game.set("oil", 30);
    let lamp = |game: &Game| game.pc.picture().color(LAMP.0 as usize, LAMP.1 as usize);
    let shining = lamp(&game);
    game.until("the oil is gone", |game| !game.is_burning());
    assert_eq!(game.get("oil"), 0);
    game.turns(8);
    assert!(shining[0] > 200 && lamp(&game)[0] < 50);
    game.turns(KNOWS + 40);
    // Straight in front of the lamp, but the sea has it.
    let before = game.boat(0);
    game.turns(100);
    let (rocks, after) = (game.rocks(), game.boat(0));
    assert!(nearest(&rocks, after.x, after.y) < nearest(&rocks, before.x, before.y));
}

#[test]
fn what_is_lit_is_what_you_see() {
    // A boat's crew asks for a place, and the picture is drawn row by row. Both must agree.
    let mut game = Game::started();
    for (angle, spread) in [(0, 60), (0x1200, 26), (-0x2000, 104), (0x3E00, 80)] {
        game.set("beam_angle", angle);
        game.set("beam_spread", spread);
        // Into the next picture, and the one after.
        game.turns(8);
        let unit = |name| game.get(name) as f64 / 16384.0;
        let (x, y) = (unit("beam_x"), unit("beam_y"));
        let reach = game.get("beam_reach") as f64;
        let picture = game.pc.picture();
        let mut wrong = 0;
        for row in 0..140 {
            for column in 0..320 {
                let from = (column - LAMP.0) as f64;
                let down = (row - LAMP.1) as f64;
                let along = from * x + down * y;
                let beside = (from * y - down * x).abs();
                let edge = along * spread as f64 / 256.0;
                let is_lit = along > 0.0 && along <= reach && beside <= edge;
                // Leave out what is within two dots of an edge.
                let is_close = (along - reach).abs() < 2.0 && beside < edge + 2.0
                    || (beside - edge).abs() < 2.0 && along < reach + 2.0
                    || along.abs() < 2.0;
                let dot = picture.dots[row as usize * picture.width + column as usize];
                if !is_close && dot < 64 && (dot & 32 != 0) != is_lit {
                    wrong += 1;
                }
            }
        }
        assert_eq!(wrong, 0, "at {angle}, {spread}");
    }
}

// Boats

#[test]
fn a_boat_in_the_light_sails_home() {
    let mut game = Game::started();
    game.put_boat(0, 160, 60);
    game.point_at(160, 60);
    game.turns(10);
    let before = game.boat(0);
    game.turns(50);
    let after = game.boat(0);
    let far = |boat: Boat| apart((boat.x, boat.y), HARBOR);
    assert!(far(after) < far(before) - 5.0, "{before:?} {after:?}");
}

#[test]
fn a_boat_in_the_dark_drifts_to_the_rocks() {
    let mut game = Game::started();
    game.point_at(0, 141);
    game.put_boat(0, 260, 60);
    let rocks = game.rocks();
    let mut last = f64::MAX;
    for _ in 0..5 {
        game.turns(60);
        let boat = game.boat(0);
        let now = nearest(&rocks, boat.x, boat.y);
        assert!(now < last, "{boat:?}");
        last = now;
    }
    game.until("it runs onto a rock", |game| game.boat(0).kind == WRECK);
    assert_eq!(game.get("lost_count"), 1);
    assert_eq!(game.get("score"), 0);
    // The wreck goes down, and leaves its place to another.
    game.turns(110);
    assert_eq!(game.boat(0).kind, EMPTY);
}

#[test]
fn a_boat_knows_the_way_for_a_moment_after_the_light() {
    let mut game = Game::started();
    game.put_boat(0, 160, 80);
    game.point_at(160, 80);
    game.turns(60);
    game.point_at(0, 141);
    let far = |game: &Game| apart((game.boat(0).x, game.boat(0).y), HARBOR);
    let before = far(&game);
    game.turns(KNOWS - 15);
    let between = far(&game);
    assert!(between < before - 10.0);
    // It is heavy, so it needs a second to forget.
    game.turns(300);
    let rocks = game.rocks();
    let boat = game.boat(0);
    assert!(boat.kind == WRECK || nearest(&rocks, boat.x, boat.y) < 40.0);
}

/// Have boats start from all over the sea on one of the charts, by day so that all of it is lit.
fn sail_from_everywhere(chart: u16) {
    let mut game = Game::started();
    let table = KEEPERS_LIGHT.address_of("charts").unwrap().1;
    let table = (table + chart * ROCKS as u16 * 4) as i16;
    game.set("rocks_now", table);
    let rocks = game.rocks();
    let all = (0..=320).step_by(20);
    let all = all.flat_map(|x| (0..=120).step_by(15).map(move |y| (x, y)));
    // Not from a rock itself.
    let places: Vec<_> = all.filter(|&(x, y)| nearest(&rocks, x, y) > 16.0).collect();
    for some in places.chunks(PLACES) {
        game.set("scene", MORNING);
        for (place, &(x, y)) in some.iter().enumerate() {
            game.put_boat(place, x, y);
        }
        let mut closest = f64::MAX;
        for turns in (0..).step_by(5) {
            assert!(turns < 1400, "one of {some:?} never comes home");
            // Or the next night would begin, with other rocks.
            game.set("scene_turns", 0);
            game.turns(5);
            let boats = (0..some.len()).map(|place| game.boat(place));
            let afloat: Vec<_> = boats.filter(|boat| boat.kind == AFLOAT).collect();
            if afloat.is_empty() {
                break;
            }
            let near = afloat.iter().map(|boat| nearest(&rocks, boat.x, boat.y));
            closest = near.fold(closest, f64::min);
        }
        assert_eq!(game.get("rocks_now"), table);
        // At night it would be a wreck from about 9 dots on.
        assert!(closest > 9.5, "{closest} from {some:?}");
    }
}

#[test]
fn lit_boats_get_around_the_rocks_of_chart_1() {
    sail_from_everywhere(0);
}

#[test]
fn lit_boats_get_around_the_rocks_of_chart_2() {
    sail_from_everywhere(1);
}

#[test]
fn lit_boats_get_around_the_rocks_of_chart_3() {
    sail_from_everywhere(2);
}

#[test]
fn lit_boats_get_around_the_rocks_of_chart_4() {
    sail_from_everywhere(3);
}

#[test]
fn boats_come_over_the_edges() {
    let mut game = Game::started();
    game.point_at(0, 141);
    for place in 0..PLACES {
        game.set("next_boat", 1);
        // As if it were a late night, with room for all.
        game.set("night_number", 9);
        game.turns(1);
        let boat = game.boat(place);
        assert_eq!(boat.kind, AFLOAT);
        let is_outside = boat.x <= 0 || boat.x >= 320 || boat.y <= 0;
        assert!(is_outside, "{boat:?}");
        assert!(boat.y < 100);
    }
}

// Points and nights

#[test]
fn a_boat_that_gets_home_is_worth_points() {
    let mut game = Game::started();
    game.put_boat(0, HARBOR.0 - 20, HARBOR.1 - 12);
    game.point_at(HARBOR.0 - 20, HARBOR.1 - 12);
    game.until("it is home", |game| game.boat(0).kind == HOME);
    assert_eq!((game.get("home_count"), game.get("score")), (1, 100));
    assert_eq!(game.get("lost_count"), 0);
}

#[test]
fn three_lost_boats_end_the_game() {
    let mut game = Game::started();
    game.point_at(0, 141);
    let rocks = game.rocks();
    for (place, rock) in rocks[..3].iter().enumerate() {
        assert_eq!(game.get("scene"), NIGHT);
        game.put_boat(place, rock.0 + 4, rock.1);
        game.turns(2);
        assert_eq!(game.get("lost_count"), place as i16 + 1);
    }
    assert_eq!(game.get("scene"), OVER);
    // A key that was held doesn't start the next one by accident.
    game.tap(Key::Left);
    assert_eq!(game.get("scene"), OVER);
    game.turns(60);
    game.tap(Key::Space);
    assert_eq!((game.get("scene"), game.get("lost_count")), (NIGHT, 0));
    assert_eq!((game.get("night_number"), game.get("score")), (1, 0));
}

#[test]
fn boats_that_are_left_dont_start_the_next_game() {
    let mut game = Game::started();
    game.point_at(0, 141);
    let rocks = game.rocks();
    // Two are still out there when the third is lost.
    game.put_boat(3, 160, 20);
    game.put_boat(4, HARBOR.0 - 40, HARBOR.1 - 30);
    for (place, rock) in rocks[..3].iter().enumerate() {
        game.put_boat(place, rock.0 + 4, rock.1);
    }
    game.until("it is over", |game| game.get("scene") == OVER);
    assert!((3..5).all(|place| game.boat(place).kind == AFLOAT));
    for turn in 0..900 {
        game.turns(1);
        let now = (game.get("scene"), game.get("lost_count"));
        assert_eq!(now, (OVER, 3), "{turn} turns later");
    }
    game.tap(Key::Space);
    assert_eq!((game.get("scene"), game.get("lost_count")), (NIGHT, 0));
}

#[test]
fn after_a_while_the_demo_comes_back() {
    let mut game = Game::started();
    game.set("scene", OVER);
    game.set("scene_turns", 990);
    game.turns(15);
    assert_eq!(game.get("is_demo") as u8, 1);
}

#[test]
fn dawn_ends_the_night() {
    let mut game = Game::started();
    let water = |game: &Game| {
        // The deepest blue at the top left, where no beam is.
        let picture = game.pc.picture();
        (0..40).map(|x| picture.color(x, 5)[2]).min().unwrap()
    };
    let by_night = water(&game);
    game.set("night_turns", NIGHT_LENGTH - DAWN_LENGTH / 2);
    game.turns(10);
    let at_dawn = water(&game);
    game.put_boat(0, 230, 120);
    game.set("oil", 4000);
    game.set("night_turns", NIGHT_LENGTH - 1);
    game.turns(2);
    assert_eq!(game.get("scene"), MORNING);
    game.turns(5);
    let by_day = water(&game);
    assert!(
        by_night < at_dawn && at_dawn < by_day,
        "{by_night} {at_dawn} {by_day}"
    );
    // A point for each 100 of the oil that is left, 4000 but for one turn.
    assert_eq!(game.get("score"), 39);
    assert!(!game.is_burning());
    // The boat that was still out sees where it goes.
    game.until("it is home", |game| game.get("home_count") == 1);
    game.until("the next night", |game| game.get("night_number") == 2);
    assert_eq!((game.get("scene"), game.get("score")), (NIGHT, 139));
    assert!(game.get("oil") > FULL_TANK - 100);
    assert!(game.is_burning());
}

#[test]
fn each_night_is_harder() {
    let mut game = Game::started();
    let first = (game.get("drift"), game.rocks());
    for night in 2..=5 {
        game.set("night_turns", NIGHT_LENGTH - 1);
        game.turns(2);
        game.set("scene_turns", 200);
        game.until("the next night", |game| game.get("night_number") == night);
    }
    assert!(game.get("drift") > first.0);
    // There are four charts, so the fifth night has the first one's.
    assert_eq!(game.rocks(), first.1);
    let most = |game: &mut Game| {
        let mut most = 0;
        // Boats that never move, as fast as they come.
        for _ in 0..60 {
            game.set("next_boat", 1);
            game.turns(1);
            let boats = (0..PLACES).filter(|&place| game.boat(place).kind == AFLOAT);
            most = most.max(boats.count());
        }
        most
    };
    assert_eq!(most(&mut game), 7);
    assert_eq!(most(&mut Game::started()), 3);
}

// By itself, at any speed, and leaving

#[test]
fn it_plays_itself_until_a_key() {
    let mut game = Game::demo();
    let (mut home, mut lost) = (0, 0);
    let mut last = (0, 0);
    for _ in 0..60 {
        game.turns(100);
        assert_eq!(game.get("is_demo") as u8, 1);
        let now = (game.get("home_count"), game.get("lost_count"));
        home += (now.0 - last.0).max(0);
        lost += (now.1 - last.1).max(0);
        last = now;
    }
    // Well enough to show how it is meant.
    assert!(home > lost && home >= 8, "{home} home, {lost} lost");
    game.tap(Key::A);
    assert_eq!(game.get("is_demo") as u8, 0);
    assert_eq!((game.get("night_number"), game.get("home_count")), (1, 0));
}

#[test]
fn doing_nothing_loses() {
    let mut game = Game::started();
    game.set("next_boat", 50);
    game.point_at(0, 141);
    // Three nights are more than enough.
    for _ in 0..90 {
        game.turns(100);
        if game.get("scene") == OVER {
            return;
        }
    }
    panic!(
        "{} home, {} lost",
        game.get("home_count"),
        game.get("lost_count")
    );
}

#[test]
fn it_is_as_fast_on_any_pc() {
    for speed in [5_000_000, 20_000_000] {
        let mut game = Game::at_speed(speed);
        let turn = game.address("turn");
        let mut turns = 0;
        let end = game.pc.cpu.ticks + speed * 4;
        while game.pc.cpu.ticks < end {
            game.pc.tick();
            turns += (game.pc.next_address().linear() == turn) as u64;
        }
        let expected = 4 * TURNS_PER_SECOND;
        assert!(
            (expected - 2..=expected + 2).contains(&turns),
            "{turns} at {speed}"
        );
    }
}

#[test]
fn the_busiest_night_has_35_pictures_a_second_on_a_slow_pc() {
    const SPEED: u64 = 5_000_000;
    let mut game = Game::at_speed(SPEED);
    game.tap(Key::Space);
    // After the words at the start, eight boats that keep still, and the widest beam over some.
    game.turns(130);
    game.set("next_boat", i16::MAX);
    game.set("beam_spread", WIDEST);
    game.set("beam_angle", 0x0C00);
    let show = game.address("show_picture");
    let turn = game.address("turn");
    let (mut pictures, mut place) = (0, 0);
    let end = game.pc.cpu.ticks + SPEED * 4;
    while game.pc.cpu.ticks < end {
        game.pc.tick();
        let at = game.pc.next_address().linear();
        pictures += (at == show) as u32;
        if at == turn {
            game.put_boat(place, 24 + place as i16 * 38, 14 + place as i16 * 3);
            place = (place + 1) % PLACES;
        }
    }
    assert!(pictures >= 35 * 4 - 1, "{pictures} in 4 seconds");
}

/// Where an interrupt leads, and the timer's number.
fn machine(pc: &Pc) -> (u16, u16, u16, u16, u32, u8) {
    let word = |at| pc.peek_word(at);
    let mode = pc.peek(0x449);
    (
        word(0x20),
        word(0x22),
        word(0x24),
        word(0x26),
        pc.timer.channels[0].from,
        mode,
    )
}

#[test]
fn escape_puts_everything_back() {
    for plays in [false, true] {
        // As DOS starts a program.
        let mut pc = Pc::default();
        let name = Name::parse(KEEPERS_LIGHT.name).unwrap();
        pc.load(name, KEEPERS_LIGHT.file, "").unwrap();
        let before = machine(&pc);
        let mut game = if plays { Game::started() } else { Game::demo() };
        let clock = |pc: &Pc| pc.peek_word(0x46C) as u32 | (pc.peek_word(0x46E) as u32) << 16;
        let during = machine(&game.pc);
        assert_ne!((during.0, during.1), (before.0, before.1));
        assert_ne!((during.2, during.3), (before.2, before.3));
        assert_eq!((during.4, during.5), (23864, 0x13));
        // The time of day goes on as if nothing were different: 18.2 a second.
        let (from, since) = (clock(&game.pc), game.pc.cpu.ticks);
        game.turns(500);
        let seconds = (game.pc.cpu.ticks - since) as f64 / game.pc.ticks_per_second as f64;
        let counted = (clock(&game.pc) - from) as f64;
        assert!(
            (counted - seconds * 18.2065).abs() < 1.5,
            "{counted} in {seconds}"
        );

        game.pc.press(Key::Escape);
        let ends = game.pc.run(game.pc.ticks_per_second);
        assert_eq!(ends, Some(Event::Stopped(Stop::Finished { code: 0 })));
        let mut after = machine(&game.pc);
        // The new number counts from the next round on.
        if let Some(later) = game.pc.timer.channels[0].later {
            after.4 = later;
        }
        assert_eq!(after, before);
    }
}

#[test]
fn it_says_what_it_needs() {
    // With hardly any memory left.
    let mut pc = Pc::default();
    let name = Name::parse(KEEPERS_LIGHT.name).unwrap();
    pc.load(name, KEEPERS_LIGHT.file, "").unwrap();
    // DOS's note about the end of memory, which its owner has to have asked for.
    while pc.cpu.ah() != 0x48 {
        pc.tick();
    }
    pc.cpu.set_bx(0xFFFF);
    let ends = pc.run(1_000_000);
    assert_eq!(ends, Some(Event::Stopped(Stop::Finished { code: 1 })));
    let printed = emu6502_pc::text::from_dos(&pc.printed.to_vec());
    assert!(printed.contains("memory"), "{printed}");
}

// Its files

/// A file as DOS has it.
fn add(drive: &mut Drive, name: &str, text: &str) {
    let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    drive.add(Name::parse(name).unwrap(), text.as_bytes());
}

fn use_tool(tool: &DosProgram, arguments: &str, drive: Drive) -> Drive {
    let mut pc = Pc::default();
    pc.drive = drive;
    let name = Name::parse(tool.name).unwrap();
    pc.load(name, tool.file, arguments).unwrap();
    let ends = pc.run(500_000_000);
    let printed = emu6502_pc::text::from_dos(&pc.printed.to_vec());
    let expected = Some(Event::Stopped(Stop::Finished { code: 0 }));
    assert_eq!(ends, expected, "{printed}");
    pc.drive
}

#[test]
fn it_is_what_its_source_makes() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../roms/keepers-light");
    let mut drive = Drive::default();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.ends_with(".asm") || name.ends_with(".inc") {
            add(&mut drive, name, &fs::read_to_string(&path).unwrap());
        }
    }
    let drive = use_tool(&MASM, "/MX KEEPER;", drive);
    let drive = use_tool(&LINK, "KEEPER,KEEPER,KEEPER/MAP;", drive);
    let made = |name| {
        drive
            .file(Name::parse(name).unwrap())
            .unwrap()
            .contents
            .to_vec()
    };
    let is_same = made("KEEPER.EXE") == KEEPERS_LIGHT.file
        && made("KEEPER.MAP") == KEEPERS_LIGHT.map.unwrap().as_bytes();
    assert!(is_same, "run scripts/build-dos.sh");
}

/// The picture in its guide. After changing how the game looks or plays on purpose,
/// `UPDATE_PICTURES=1 cargo test -p emu6502-roms --test keepers_light` takes a new one. Look at
/// it before keeping it.
#[test]
fn it_looks_as_it_did() {
    let mut game = Game::at_speed(20_000_000);
    game.tap(Key::Space);
    game.set("next_boat", i16::MAX);
    game.turns(130);
    for (place, (x, y)) in [(60, 88), (214, 50), (206, 98), (290, 40)]
        .into_iter()
        .enumerate()
    {
        game.put_boat(place, x, y);
    }
    game.set("beam_spread", 58);
    game.point_at(204, 60);
    game.set("oil", 9000);
    game.set("night_turns", 1200);
    game.turns(6);
    let picture = game.pc.picture();
    let (width, height) = (picture.width, picture.height);
    let colors = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let ours: Vec<u8> = colors.flat_map(|(x, y)| picture.color(x, y)).collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/keepers-light.png");
    if std::env::var_os("UPDATE_PICTURES").is_some() {
        let file = File::create(&path).unwrap();
        let mut encoder = png::Encoder::new(file, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&ours)
            .unwrap();
    }
    let file = BufReader::new(File::open(&path).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut kept = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut kept).unwrap();
    assert!(ours == kept, "the picture has changed");
}
