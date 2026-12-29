//! Plays Pellet Eater with a joystick and checks its rules.
//!
//! Some tests set up a situation first by changing the game's own variables,
//! found by name, just as you could in the debugger.

use std::collections::VecDeque;

use emu6502_c64::{Key, Machine, Roms, C64};
use emu6502_roms::{open_roms, PELLET_EATER};

/// Places in the maze are numbered by row times 16 plus column.
const NEST: u8 = 0x36;
const SOLID: u8 = 0x11;
const PLACES: u16 = 7 * 16;
const PELLETS: u32 = 80;

const PLAYING: u8 = 0;
const GAME_OVER: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Up,
    Right,
    Down,
    Left,
}
use Way::*;

const WAYS: [Way; 4] = [Up, Right, Down, Left];

impl Way {
    fn from(self, place: u8) -> u8 {
        match self {
            Up => place.wrapping_sub(16),
            Right => place.wrapping_add(1),
            Down => place.wrapping_add(16),
            Left => place.wrapping_sub(1),
        }
    }
}

struct Game {
    c64: C64,
}

impl Game {
    /// The game as it loads, playing itself.
    fn demo() -> Self {
        let mut c64 = C64::new(Roms::default());
        c64.load_program(PELLET_EATER.file).unwrap();
        let mut game = Game { c64 };
        game.turns(30);
        game
    }

    /// A real game, at the moment the hamster can first move.
    fn started() -> Self {
        let mut game = Self::demo();
        game.c64.joystick2.fire = true;
        game.turns(3);
        game.c64.joystick2.fire = false;
        assert_eq!(game.get("demo"), 0);
        game.until("play begins", |game| game.get("mode") == PLAYING);
        game
    }

    /// A real game with every owl shut away.
    fn without_owls() -> Self {
        let mut game = Self::started();
        for owl in 1..4 {
            game.shut_away(owl);
        }
        game
    }

    /// Stop an owl, inside a lump of soil with no way in.
    fn shut_away(&mut self, owl: u16) {
        self.set_at("place", owl, SOLID);
        self.set_at("step", owl, 0);
        self.set_at("speed", owl, 0);
        self.set_at("speed_part", owl, 0);
    }

    fn address(&self, name: &str) -> u16 {
        PELLET_EATER
            .address_of(name)
            .unwrap_or_else(|| panic!("the game has no {name}"))
    }

    fn get(&self, name: &str) -> u8 {
        self.get_at(name, 0)
    }

    fn get_at(&self, name: &str, index: u16) -> u8 {
        self.c64.ram[(self.address(name) + index) as usize]
    }

    fn set(&mut self, name: &str, value: u8) {
        self.set_at(name, 0, value);
    }

    fn set_at(&mut self, name: &str, index: u16, value: u8) {
        let address = self.address(name) + index;
        self.c64.poke(address, value);
    }

    /// Play some turns, each a 50th of a second. Stop between two, when the
    /// game has finished with one and not begun the next.
    fn turns(&mut self, count: u32) {
        let turn = self.address("turn");
        for _ in 0..count {
            for at_start in [false, true] {
                self.c64.run_until(1_000_000, |c64| {
                    (c64.cpu.next_instruction() == Some(turn)) == at_start
                });
            }
        }
    }

    /// Play until something is true, for up to a minute of game time.
    fn until(&mut self, what: &str, mut done: impl FnMut(&Game) -> bool) {
        for _ in 0..3000 {
            if done(self) {
                return;
            }
            self.turns(1);
        }
        panic!("never happened: {what}");
    }

    fn push(&mut self, way: Option<Way>) {
        let stick = &mut self.c64.joystick2;
        stick.up = way == Some(Up);
        stick.right = way == Some(Right);
        stick.down = way == Some(Down);
        stick.left = way == Some(Left);
    }

    fn place(&self) -> u8 {
        self.get("place")
    }

    fn put_hamster(&mut self, place: u8) {
        self.set("place", place);
        self.set("step", 0);
        self.set("walking", 0);
        self.set("wanted", 0xFF);
    }

    fn open(&self, place: u8, way: Way) -> bool {
        self.get_at("links", place as u16) & 1 << way as u8 != 0
    }

    fn score(&self) -> u32 {
        // Two decimal digits to a byte, highest first
        (0..3).fold(0, |total, at| {
            let byte = self.get_at("score", at) as u32;
            total * 100 + (byte >> 4) * 10 + (byte & 15)
        })
    }

    fn pellets(&self) -> u32 {
        (0..PLACES)
            .map(|place| self.get_at("pellets", place) as u32)
            .sum()
    }

    /// Push towards the nearest place that fits. Turns have to be asked for
    /// before the hamster gets there, so plan from the place it is heading for.
    fn head_for(&mut self, goal: impl Fn(u8) -> bool) {
        let mut from = self.place();
        if self.get("walking") == 1 {
            from = WAYS[self.get("heading") as usize].from(from);
            if goal(from) {
                self.push(None);
                self.turns(1);
                return;
            }
        }
        let mut seen = [false; 256];
        let mut queue = VecDeque::from([(from, None)]);
        seen[from as usize] = true;
        while let Some((place, first)) = queue.pop_front() {
            for way in WAYS {
                let next = way.from(place);
                if self.open(place, way) && !seen[next as usize] {
                    let first = first.or(Some(way));
                    if goal(next) {
                        self.push(first);
                        self.turns(1);
                        return;
                    }
                    seen[next as usize] = true;
                    queue.push_back((next, first));
                }
            }
        }
        panic!("no way there from {from:02x}");
    }

    /// Walk to the nearest pellet and pick it up.
    fn gather(&mut self) {
        let before = self.get("cheeks");
        for _ in 0..1000 {
            if self.get("cheeks") > before {
                return;
            }
            let pellets = self.address("pellets") as usize;
            let pellets = self.c64.ram[pellets..][..PLACES as usize].to_vec();
            self.head_for(|place| pellets.get(place as usize) == Some(&1));
        }
        panic!("never got a pellet from {:02x}", self.place());
    }

    fn go_home(&mut self) {
        for _ in 0..1000 {
            if self.place() == NEST {
                self.turns(2);
                return;
            }
            self.head_for(|place| place == NEST);
        }
        panic!("never got home from {:02x}", self.place());
    }

    fn message(&self) -> String {
        self.c64.text()[24].trim().to_string()
    }
}

// Moving

#[test]
fn the_hamster_follows_the_joystick_and_stops_at_walls() {
    let mut game = Game::without_owls();
    game.put_hamster(0x00);
    assert!(!game.open(0x00, Up) && !game.open(0x00, Left));
    game.push(Some(Up));
    game.turns(30);
    assert_eq!((game.place(), game.get("step")), (0x00, 0), "into a wall");
    game.push(Some(Right));
    game.until("the far corner", |game| game.place() == 0x0C);
    game.turns(30);
    assert_eq!((game.place(), game.get("step")), (0x0C, 0), "at the end");
}

#[test]
fn w_a_s_and_d_move_it_too() {
    for (key, way) in [
        (Key::W, Up),
        (Key::A, Left),
        (Key::S, Down),
        (Key::D, Right),
    ] {
        let mut game = Game::without_owls();
        let place = (0..PLACES as u8)
            .find(|&place| game.open(place, way) && place != NEST)
            .unwrap();
        game.put_hamster(place);
        game.c64.keyboard.press(key);
        game.until("a step", |game| game.place() != place);
        assert_eq!(game.place(), way.from(place), "{key:?}");
    }
}

#[test]
fn an_early_turn_happens_at_the_next_opening() {
    let mut game = Game::without_owls();
    // Somewhere to run left with no way up yet, but one at the next place
    let place = (0..PLACES as u8)
        .find(|&place| {
            let next = Left.from(place);
            game.open(place, Left) && !game.open(place, Up) && game.open(next, Up)
        })
        .unwrap();
    game.put_hamster(place);
    game.push(Some(Left));
    game.until("running", |game| game.get("step") > 6);
    game.push(Some(Up));
    game.turns(2);
    game.push(None); // Asked for, and let go
    assert_eq!(game.place(), place, "it has not got there yet");
    let corner = Left.from(place);
    game.until("the turn", |game| game.place() == Up.from(corner));
}

#[test]
fn it_can_turn_back_between_places() {
    let mut game = Game::without_owls();
    game.put_hamster(0x01);
    game.push(Some(Right));
    game.until("halfway", |game| game.get("step") > 10);
    game.push(Some(Left));
    game.until("back again", |game| game.place() == 0x00);
}

// Carrying and banking

#[test]
fn pellets_only_score_at_the_nest() {
    let mut game = Game::without_owls();
    game.gather();
    assert_eq!(game.get("cheeks"), 1);
    assert_eq!((game.score(), game.pellets()), (0, PELLETS - 1));
    game.go_home();
    assert_eq!(game.get("cheeks"), 0);
    assert_eq!(game.score(), 10);
}

#[test]
fn a_full_load_is_worth_more_than_eight_small_ones() {
    let mut game = Game::without_owls();
    while game.get("cheeks") < 8 {
        game.gather();
    }
    assert_eq!(game.score(), 0);
    game.go_home();
    assert_eq!(game.get("cheeks"), 0);
    assert_eq!(game.score(), 640);
}

#[test]
fn full_cheeks_leave_pellets_where_they_are() {
    let mut game = Game::without_owls();
    game.put_hamster(0x00);
    game.set("cheeks", 8);
    game.push(Some(Right));
    game.until("crossing pellets", |game| game.place() == 0x04);
    assert_eq!((game.get("cheeks"), game.pellets()), (8, PELLETS));
}

#[test]
fn a_fuller_hamster_is_slower() {
    let turns_with = |cheeks: u8| {
        let mut game = Game::without_owls();
        for place in 0..PLACES {
            game.set_at("pellets", place, 0);
        }
        game.put_hamster(0x00);
        game.set("cheeks", cheeks);
        game.push(Some(Right));
        let mut turns = 0;
        game.until("the far corner", |game| {
            turns += 1;
            game.place() == 0x0C
        });
        turns
    };
    let times: Vec<_> = (0..=8).map(turns_with).collect();
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "{times:?}");
}

// Owls

#[test]
fn an_owl_takes_a_life_and_spills_the_cheeks() {
    let mut game = Game::without_owls();
    for _ in 0..5 {
        game.gather();
    }
    assert_eq!((game.get("cheeks"), game.pellets()), (5, PELLETS - 5));
    // Drop an owl right in front of it
    let here = game.place();
    game.set_at("place", 1, here);
    game.until("caught", |game| game.get("lives") == 2);
    game.turns(3);
    assert_eq!((game.get("cheeks"), game.score()), (0, 0));
    assert_eq!(game.pellets(), PELLETS, "all back in the maze");

    // Then everyone goes back to where they started
    game.push(None);
    game.until("another try", |game| game.get("mode") == PLAYING);
    assert_eq!(game.place(), NEST);
    assert_eq!(game.get("lives"), 2);
}

#[test]
fn the_hunter_comes_for_a_hamster_that_waits() {
    let mut game = Game::started();
    game.shut_away(2);
    game.shut_away(3);
    game.put_hamster(0x60);
    game.until("caught", |game| game.get("lives") == 2);
}

#[test]
fn the_guard_waits_by_the_nest_for_a_loaded_hamster() {
    // How often the guard is within two steps of the nest
    let near_nest = |cheeks: u8| {
        let mut game = Game::started();
        game.shut_away(1);
        game.shut_away(3);
        game.put_hamster(0x64);
        game.set("cheeks", cheeks);
        let mut near = 0;
        for _ in 0..1500 {
            game.turns(1);
            let guard = game.get_at("place", 2);
            let away = (guard >> 4).abs_diff(NEST >> 4) + (guard & 15).abs_diff(NEST & 15);
            near += u32::from(away <= 2);
        }
        near
    };
    let (loaded, empty) = (near_nest(6), near_nest(0));
    assert!(loaded > 2 * empty, "{loaded} turns, and {empty} unloaded");
}

#[test]
fn owls_keep_to_the_paths_and_out_of_the_nest() {
    let mut game = Game::started();
    let mut before = [0, 1, 2, 3].map(|owl| game.get_at("place", owl));
    let mut visited = [[false; 256]; 4];
    for _ in 0..6000 {
        // A safe hamster, so the game never stops
        game.put_hamster(NEST);
        game.turns(1);
        for owl in 1..4 {
            let (from, to) = (before[owl], game.get_at("place", owl as u16));
            assert_ne!(to, NEST);
            let walked = WAYS
                .iter()
                .any(|&way| game.open(from, way) && way.from(from) == to);
            assert!(from == to || walked, "owl {owl}: {from:02x} to {to:02x}");
            before[owl] = to;
            visited[owl][to as usize] = true;
        }
    }
    assert_eq!(game.get("lives"), 3, "the nest is safe");
    let places = visited.map(|places| places.iter().filter(|&&seen| seen).count());
    assert!(places[3] > 60, "the drifter gets everywhere: {places:?}");
}

// Levels and game over

#[test]
fn clearing_the_maze_starts_a_faster_level() {
    let mut game = Game::without_owls();
    let pace = |game: &Game| (game.get_at("speed", 1), game.get_at("speed_part", 1));
    // Clear all of it, by joystick alone
    while game.get("unbanked") > 0 {
        while game.get("cheeks") < 8 && game.pellets() > 0 {
            game.gather();
        }
        game.go_home();
    }
    assert_eq!(game.score(), 10 * 640);
    game.push(None);
    assert_eq!(game.get("level"), 1);
    game.until("the next level", |game| {
        game.get("level") == 2 && game.get("mode") == PLAYING
    });
    assert_eq!(game.pellets(), PELLETS);
    assert_eq!(game.get("unbanked") as u32, PELLETS);
    assert_eq!(game.score(), 6400, "the score is kept");
    let first = pace(&Game::started());
    assert!(pace(&game) > first, "{:?} after {first:?}", pace(&game));
}

#[test]
fn the_third_life_ends_the_game() {
    let mut game = Game::started();
    game.set_at("score", 1, 0x12);
    for lives in [2, 1, 0] {
        game.put_hamster(0x03);
        game.set_at("place", 1, 0x03);
        game.set_at("step", 1, 0);
        game.until("caught", |game| game.get("lives") == lives);
        if lives > 0 {
            game.until("another try", |game| game.get("mode") == PLAYING);
        }
    }
    game.until("game over", |game| game.get("mode") == GAME_OVER);
    game.turns(5);
    let message = game.message();
    assert!(message.contains("GAME OVER"), "{message}");
    assert!(message.contains("001200"), "it shows the score: {message}");
    game.until("the demo", |game| game.get("demo") == 1);
}

// The demo

#[test]
fn left_alone_it_plays_itself() {
    let mut game = Game::demo();
    assert_eq!(game.get("demo"), 1);
    let mut visited = [false; 256];
    let mut best = 0;
    for _ in 0..60 * 50 {
        game.turns(1);
        visited[game.place() as usize] = true;
        best = best.max(game.score());
    }
    assert_eq!(game.get("demo"), 1);
    let places = visited.iter().filter(|&&seen| seen).count();
    assert!(places >= 30, "{places} places");
    assert!(best >= 640, "{best} points");
}

#[test]
fn fire_or_space_starts_a_game() {
    let mut game = Game::demo();
    game.until("the demo to score", |game| game.score() > 0);
    game.c64.keyboard.press(Key::Space);
    game.turns(3);
    assert_eq!((game.get("demo"), game.score()), (0, 0));
    assert_eq!((game.get("lives"), game.pellets()), (3, PELLETS));
    assert_eq!(game.place(), NEST);
    assert_eq!(Game::started().get("demo"), 0);
}

// Drawing

#[test]
fn animals_leave_no_trail() {
    const SCREEN: usize = 0x0400;
    const BACKDROP: usize = 0x4400;
    const SPARES: std::ops::RangeInclusive<u8> = 0x80..=0xC7;
    let mut game = Game::demo();
    for turn in 0..3000 {
        game.turns(1);
        let mut covered = 0;
        for at in 0..22 * 40 {
            let (shown, behind) = (game.c64.ram[SCREEN + at], game.c64.ram[BACKDROP + at]);
            if SPARES.contains(&shown) {
                covered += 1;
            } else {
                assert_eq!(shown, behind, "turn {turn}, tile {at}");
            }
        }
        // Four animals of 4 or 6 tiles each, unless they overlap
        assert!((4..=24).contains(&covered), "turn {turn}: {covered}");
    }
}

/// When animals overlap, the one on top is drawn over a copy of the one below.
/// Try the routine that makes the copy on every shape there is.
#[test]
fn an_animal_behind_another_is_copied_whole() {
    const SHAPES: usize = 0x3000;
    const COPY: u16 = 0xC000;
    const RETURN: u16 = 0xC100;
    let mut game = Game::demo();
    let routine = game.address("copy_character");
    let strip = game.address("strip");
    for shape in 0..=255u8 {
        for offset in [0, 8, 16] {
            game.set("offset", offset);
            game.c64.poke(strip, COPY as u8);
            game.c64.poke(strip + 1, (COPY >> 8) as u8);
            game.c64.cpu.x = shape;
            // Call it, as JSR would
            game.c64.cpu.sp = 0xFD;
            game.c64.ram[0x01FE..=0x01FF].copy_from_slice(&(RETURN - 1).to_le_bytes());
            game.c64.cpu.jump_to(routine);
            game.c64
                .run_until(1000, |c64| c64.cpu.next_instruction() == Some(RETURN));

            let copied = &game.c64.ram[COPY as usize + offset as usize..][..8];
            let original = &game.c64.ram[SHAPES + shape as usize * 8..][..8];
            assert_eq!(copied, original, "shape {shape:02X} at offset {offset}");
        }
    }
}

#[test]
fn the_screen_only_changes_while_the_beam_is_away() {
    const MAZE: std::ops::Range<u16> = 0x0400..0x0400 + 22 * 40;
    let mut game = Game::demo();
    game.until("play begins", |game| game.get("mode") == PLAYING);
    for _ in 0..600 * 19656 {
        let cycle = game.c64.tick();
        if cycle.is_write && MAZE.contains(&cycle.address) && game.get("mode") == PLAYING {
            let line = game.c64.vic.line;
            assert!(!(50..=250).contains(&line), "changed at line {line}");
        }
    }
}

// An ordinary program

#[test]
fn it_needs_no_system_software_sprites_or_sound() {
    let play = |roms: Roms| {
        let mut c64 = C64::new(roms);
        c64.load_program(PELLET_EATER.file).unwrap();
        // Compare by the game's own clock: with ROMs, it starts mid-frame
        let turns = PELLET_EATER.address_of("turns").unwrap();
        c64.run_until(60_000_000, |c64| {
            c64.peek(turns) == 0xE8 && c64.peek(turns + 1) == 3
        });
        c64.run_frame(|_| false);
        c64
    };
    let bare = play(Roms::default());
    let with_roms = play(open_roms());
    assert_eq!(bare.vic.picture, with_roms.vic.picture);
    assert_eq!(bare.unsupported.names().count(), 0);
}

#[test]
fn it_keeps_up_with_the_screen() {
    let mut game = Game::demo();
    let start = game.c64.vic.frame;
    game.turns(3000);
    let missed = game.c64.vic.frame - start - 3000;
    assert!(missed <= 30, "{missed} frames missed in 3000 turns");
}

#[test]
fn the_same_moves_give_the_same_game() {
    let play = || {
        let mut game = Game::started();
        // A made-up but fixed series of moves
        let mut seed = 12345u32;
        for _ in 0..200 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            game.push(Some(WAYS[(seed >> 16) as usize % 4]));
            game.turns(1 + (seed >> 20) % 15);
        }
        game
    };
    let (first, second) = (play(), play());
    assert_eq!(first.score(), second.score());
    assert!(first.c64 == second.c64, "every byte and chip is the same");
}
