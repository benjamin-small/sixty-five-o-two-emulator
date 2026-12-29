//! Turnip Patrol, played by joystick and checked against its rules. The tests
//! look at the game's own variables by name, and sometimes change them to set a
//! scene.

use emu6502_c64::{Key, Machine, Roms, C64};
use emu6502_roms::{open_roms, TURNIP_PATROL};

// From the game's variables.inc
const PLAYING: u8 = 0;
const GAME_OVER: u8 = 4;
const LEFT: u8 = 0;
const RIGHT: u8 = 1;
const DOWN: u8 = 2;
const DIVING: u8 = 1;
const PULLING: u8 = 2;
const CLIMBING: u8 = 3;
const POPPED: u8 = 4;
const PEA: u8 = 1;
const SLIME: u8 = 2;
const TURNIP: u8 = 3;
const SPLAT: u8 = 4;
const FIRST_SLIME: u16 = 2;
const FIRST_TURNIP: u16 = 5;
const THINGS: u16 = 7;
const SPOTS: u16 = 8;
const ALIENS: u16 = 32;
const FLEET_OFFSET: u8 = 96;
const FLEET_LOWEST: u8 = 8;
const RIGHT_EDGE: u8 = 152;
const MOLE_LINE: u8 = 152;

struct Game {
    c64: C64,
    /// Whether to put off raids and slime for ever.
    peaceful: bool,
}

impl Game {
    /// The game as it loads, playing itself.
    fn demo() -> Self {
        let mut c64 = C64::new(Roms::default());
        c64.load_program(TURNIP_PATROL.file).unwrap();
        let mut game = Game {
            c64,
            peaceful: false,
        };
        game.turns(30);
        game
    }

    /// A real game, at the moment the first fleet starts to move.
    fn started() -> Self {
        let mut game = Self::demo();
        game.c64.joystick2.fire = true;
        game.turns(3);
        game.c64.joystick2.fire = false;
        assert_eq!(game.get("demo"), 0);
        game.until("play begins", |game| game.get("mode") == PLAYING);
        game.clear_things();
        game
    }

    /// A real game in which the aliens keep still and leave the mole alone.
    fn peaceful() -> Self {
        let mut game = Self::started();
        game.set("fleet_speed", 0);
        game.peaceful = true;
        game
    }

    fn clear_things(&mut self) {
        for thing in 0..THINGS {
            self.set_at("thing_kind", thing, 0);
        }
    }

    fn address(&self, name: &str) -> u16 {
        TURNIP_PATROL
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
            if self.peaceful {
                self.set("next_raid", 255);
                self.set("next_slime", 255);
            }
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

    fn score(&self) -> u32 {
        // Two decimal digits to a byte, highest first
        (0..3).fold(0, |total, at| {
            let byte = self.get_at("score", at) as u32;
            total * 100 + (byte >> 4) * 10 + (byte & 15)
        })
    }

    /// How many turnips are in the patch.
    fn planted(&self) -> usize {
        (0..SPOTS)
            .filter(|&spot| self.get_at("patch", spot) == 1)
            .count()
    }

    fn message(&self) -> String {
        self.c64.text()[24].trim().to_string()
    }

    /// Put something small in the air.
    fn put_thing(&mut self, thing: u16, kind: u8, x: u8, y: u8) {
        self.set_at("thing_kind", thing, kind);
        self.set_at("thing_x", thing, x);
        self.set_at("thing_y", thing, y);
        self.set_at("thing_time", thing, 0);
    }

    /// Put raider 0 in the air, after the turnip in a spot.
    fn put_raider(&mut self, state: u8, x: u8, y: u8, spot: u8) {
        self.set("raider_state", state);
        self.set("raider_kind", 0);
        self.set("raider_x", x);
        self.set("raider_middle", x);
        self.set("raider_y", y);
        self.set("raider_spot", spot);
        self.set("raider_time", 0);
        if state == CLIMBING {
            self.set_at("patch", spot as u16, 0);
            self.set_at("spot_stale", spot as u16, 2);
        }
    }

    /// Where an alien of the fleet is, in double pixels and lines.
    fn alien(&self, alien: u16) -> (u8, u8) {
        let (row, column) = (alien / 8, alien % 8);
        let x = (self.get_at("row_x", row) + 12 * column as u8) - FLEET_OFFSET;
        (x, self.get_at("row_top", row) * 8)
    }

    fn living(&self) -> Vec<u16> {
        (0..ALIENS)
            .filter(|&alien| self.get_at("alive", alien) == 1)
            .collect()
    }

    /// Leave only these aliens in the fleet.
    fn keep_only(&mut self, aliens: &[u16]) {
        for alien in self.living() {
            if !aliens.contains(&alien) {
                self.set_at("alive", alien, 0);
                let column = alien % 8;
                let left = self.get_at("column_count", column) - 1;
                self.set_at("column_count", column, left);
            }
        }
        self.set("aliens", aliens.len() as u8);
    }
}

// The mole

#[test]
fn the_mole_runs_with_the_joystick_and_stops_at_the_edges() {
    let mut game = Game::peaceful();
    game.set("mole_x", 20);
    game.c64.joystick2.left = true;
    game.turns(10);
    assert_eq!(game.get("mole_x"), 10);
    game.turns(30);
    assert_eq!(game.get("mole_x"), 0);
    game.c64.joystick2.left = false;
    game.c64.joystick2.right = true;
    game.turns(200);
    assert_eq!(game.get("mole_x"), RIGHT_EDGE);
}

#[test]
fn a_s_d_and_space_work_too() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    game.c64.keyboard.press(Key::D);
    game.turns(10);
    assert_eq!(game.get("mole_x"), start + 10);
    game.c64.keyboard.release(Key::D);
    game.c64.keyboard.press(Key::A);
    game.turns(15);
    assert_eq!(game.get("mole_x"), start - 5);
    game.c64.keyboard.release(Key::A);
    game.c64.keyboard.press(Key::Space);
    game.turns(1);
    assert_eq!(game.get_at("thing_kind", 1), PEA);
    game.c64.keyboard.press(Key::S);
    game.turns(1);
    assert_ne!(game.get("ducking"), 0);
}

#[test]
fn it_shoots_on_the_run() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    game.c64.joystick2.right = true;
    game.c64.joystick2.fire = true;
    game.turns(5);
    assert_eq!(game.get("mole_x"), start + 5);
    assert_eq!(game.get_at("thing_kind", 1), PEA);
    let pea = game.get_at("thing_x", 1);
    assert!((start..start + 8).contains(&pea), "from its head: {pea}");
    assert!(game.get_at("thing_y", 1) < MOLE_LINE);
}

#[test]
fn it_has_two_peas_in_the_air_at_most() {
    let mut game = Game::peaceful();
    game.keep_only(&[0]);
    game.set("mole_x", RIGHT_EDGE);
    game.c64.joystick2.fire = true;
    let mut most = 0;
    for _ in 0..200 {
        game.turns(1);
        let peas = (0..THINGS)
            .filter(|&thing| game.get_at("thing_kind", thing) == PEA)
            .count();
        most = most.max(peas);
    }
    assert_eq!(most, 2);
}

#[test]
fn a_ducking_mole_neither_moves_nor_shoots() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    game.c64.joystick2.down = true;
    game.c64.joystick2.right = true;
    game.c64.joystick2.fire = true;
    game.turns(20);
    assert_eq!(game.get("mole_x"), start);
    assert_eq!(game.get_at("thing_kind", 1), 0);
    game.c64.joystick2.down = false;
    game.turns(2);
    assert_eq!(game.get("mole_x"), start + 2, "up again at once");
}

#[test]
fn joystick_1_does_nothing() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    for push in 0..5 {
        let stick = &mut game.c64.joystick1;
        stick.up = push == 0;
        stick.down = push == 1;
        stick.left = push == 2;
        stick.right = push == 3;
        stick.fire = push == 4;
        game.turns(5);
        assert_eq!(game.get("stick"), 0, "push {push}");
        assert_eq!(game.get("mole_x"), start);
    }
    // Nor does it start a game
    let mut demo = Game::demo();
    demo.c64.joystick1.fire = true;
    demo.turns(10);
    assert_eq!(demo.get("demo"), 1);
}

// The fleet

#[test]
fn a_pea_removes_the_alien_it_hits() {
    for (alien, points) in [(0, 40), (9, 30), (18, 20), (27, 10)] {
        let mut game = Game::peaceful();
        game.keep_only(&[7, alien]);
        let (x, y) = game.alien(alien);
        game.put_thing(0, PEA, x + 4, y + 28);
        game.until("a hit", |game| game.get("aliens") == 1);
        assert_eq!(game.living(), [7]);
        assert_eq!(game.get("thing_kind"), 0, "the pea is gone too");
        assert_eq!(game.score(), points);
    }
}

#[test]
fn a_pea_passes_through_gaps() {
    let mut game = Game::peaceful();
    // In the first fleet, 1, 9, and nobody else, are in the second column
    game.keep_only(&[1, 9]);
    let (x, _) = game.alien(9);
    game.set_at("alive", 9, 0);
    game.put_thing(0, PEA, x + 4, 100);
    game.until("the one above is hit", |game| game.get_at("alive", 1) == 0);

    // Between two columns there is nothing to hit
    let mut game = Game::peaceful();
    let (x, _) = game.alien(1);
    game.put_thing(0, PEA, x + 8 + 1, 100);
    let before = game.living();
    game.until("it leaves", |game| game.get("thing_kind") == 0);
    assert_eq!(game.living(), before);
    assert_eq!(game.score(), 0);
}

#[test]
fn the_fleet_sways_and_sinks_but_not_onto_the_mole() {
    let mut game = Game::peaceful();
    game.set("fleet_speed", 255);
    game.set("mole_x", 0);
    let mut turns_at_edges = 0;
    let (mut lowest, mut way) = (0, game.get("fleet_way"));
    for _ in 0..6000 {
        game.turns(1);
        for &alien in &game.living() {
            let (x, _) = game.alien(alien);
            assert!(x <= RIGHT_EDGE, "alien {alien} at {x}");
        }
        for row in 0..4 {
            let sunk = game.get_at("row_top", row) - 2 * row as u8;
            assert!(sunk <= FLEET_LOWEST);
            lowest = lowest.max(sunk);
        }
        let now = game.get("fleet_way");
        if now != way && now != DOWN {
            assert!(now == LEFT || now == RIGHT);
            turns_at_edges += 1;
        }
        way = now;
    }
    assert_eq!(lowest, FLEET_LOWEST);
    assert!(turns_at_edges > 8, "{turns_at_edges}");
}

#[test]
fn a_fleet_with_its_sides_shot_away_uses_the_whole_sky() {
    for alien in [0, 7] {
        let mut game = Game::peaceful();
        game.set("fleet_speed", 255);
        game.keep_only(&[alien]);
        let mut seen = [255, 0];
        for _ in 0..2500 {
            game.turns(1);
            let (x, _) = game.alien(alien);
            seen = [seen[0].min(x), seen[1].max(x)];
        }
        // The rows are a pixel apart, so it may stop just short
        assert!(
            seen[0] == 0 && seen[1] >= RIGHT_EDGE - 3,
            "{alien}: {seen:?}"
        );
    }
}

// Raiders and turnips

#[test]
fn a_raider_takes_a_turnip_and_gets_away() {
    let mut game = Game::started();
    game.set("fleet_speed", 0);
    let aliens = game.living().len();
    game.set("next_raid", 0);
    game.turns(1);
    game.peaceful = true;
    assert_eq!(game.get_at("raider_state", 1), DIVING);
    assert_eq!(game.living().len(), aliens - 1, "it left the fleet");
    let spot = game.get_at("raider_spot", 1) as u16;

    game.until("pulling", |game| game.get_at("raider_state", 1) == PULLING);
    assert_eq!(game.get_at("raider_x", 1), 4 * (5 * spot as u8 + 1));
    assert_eq!(game.planted(), 8, "it takes a moment");
    game.until("climbing", |game| {
        game.get_at("raider_state", 1) == CLIMBING
    });
    assert_eq!((game.planted(), game.get_at("patch", spot)), (7, 0));
    game.until("gone", |game| game.get_at("raider_state", 1) == 0);
    game.turns(100);
    assert_eq!(game.planted(), 7);
    assert_eq!(game.living().len(), aliens - 1, "it doesn't come back");
}

#[test]
fn two_raid_at_most_and_for_different_turnips() {
    let mut game = Game::started();
    let mut most = 0;
    for _ in 0..3000 {
        game.set("next_raid", 0);
        game.turns(1);
        let raiding: Vec<_> = (0..2)
            .filter(|&raider| (DIVING..=PULLING).contains(&game.get_at("raider_state", raider)))
            .map(|raider| game.get_at("raider_spot", raider))
            .collect();
        if let [first, second] = raiding[..] {
            assert_ne!(first, second);
        }
        most = most.max(raiding.len());
    }
    assert_eq!(most, 2);
}

#[test]
fn a_raider_shot_on_its_way_down_takes_nothing() {
    let mut game = Game::peaceful();
    game.put_raider(DIVING, 60, 80, 3);
    game.put_thing(0, PEA, 64, 120);
    game.until("a hit", |game| game.get("thing_kind") == 0);
    assert_eq!(game.score(), 80, "twice what it is worth in the fleet");
    game.until("it goes", |game| game.get("raider_state") == 0);
    assert_eq!(game.planted(), 8);
    assert_eq!(game.get_at("thing_kind", FIRST_TURNIP), 0);
}

/// Shoot a raider that has a turnip, high up over the middle.
fn turnip_falling() -> Game {
    let mut game = Game::peaceful();
    game.put_raider(CLIMBING, 60, 70, 3);
    game.put_thing(0, PEA, 64, 100);
    game.until("it drops", |game| {
        game.get_at("thing_kind", FIRST_TURNIP) == TURNIP
    });
    assert_eq!((game.planted(), game.score()), (7, 80));
    game
}

#[test]
fn a_caught_turnip_goes_back_in_the_patch() {
    let mut game = turnip_falling();
    while game.get_at("thing_kind", FIRST_TURNIP) == TURNIP {
        // Stay right under it
        let x = game.get_at("thing_x", FIRST_TURNIP);
        game.set("mole_x", x - 2);
        game.turns(1);
    }
    assert_eq!(game.planted(), 8);
    assert_eq!(game.score(), 180);
    assert_eq!(game.message(), "CAUGHT IT!");
}

#[test]
fn a_dropped_turnip_is_lost() {
    let mut game = turnip_falling();
    game.set("mole_x", 0);
    game.until("it lands", |game| {
        game.get_at("thing_kind", FIRST_TURNIP) != TURNIP
    });
    assert_eq!((game.planted(), game.score()), (7, 80));
    assert_eq!(game.message(), "SQUASHED!");
}

/// Otherwise it would always land on whoever shot it down.
#[test]
fn a_falling_turnip_tumbles_to_one_side() {
    let mut game = turnip_falling();
    let start = game.get_at("thing_x", FIRST_TURNIP);
    game.set("mole_x", 0);
    let mut last = start;
    while game.get_at("thing_kind", FIRST_TURNIP) == TURNIP {
        last = game.get_at("thing_x", FIRST_TURNIP);
        game.turns(1);
    }
    assert!(last.abs_diff(start) > 12, "from {start} to {last}");
}

// Slime

#[test]
fn slime_stuns_the_mole_for_a_second() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    game.put_thing(FIRST_SLIME, SLIME, start / 4 * 4, 130);
    game.until("it lands", |game| game.get("dizzy") > 0);
    assert_eq!(game.get_at("thing_kind", FIRST_SLIME), 0);
    game.c64.joystick2.right = true;
    game.c64.joystick2.fire = true;
    let mut stuck = 0;
    while game.get("mole_x") == start {
        game.turns(1);
        assert!(game.get("mole_x") > start || game.get_at("thing_kind", 1) == 0);
        stuck += 1;
    }
    assert!((45..=55).contains(&stuck), "{stuck} turns");
    assert_eq!(game.planted(), 8);
}

#[test]
fn slime_misses_a_mole_that_ducks() {
    let mut game = Game::peaceful();
    let start = game.get("mole_x");
    game.put_thing(FIRST_SLIME, SLIME, start / 4 * 4, 130);
    game.c64.joystick2.down = true;
    game.until("it lands", |game| {
        assert_eq!(game.get("dizzy"), 0);
        game.get_at("thing_kind", FIRST_SLIME) == 0
    });
}

#[test]
fn the_fleet_drops_slime() {
    let mut game = Game::started();
    game.until("slime", |game| {
        (FIRST_SLIME..FIRST_TURNIP).any(|thing| game.get_at("thing_kind", thing) == SLIME)
    });
}

// Fleets and the end

#[test]
fn clearing_a_fleet_grows_a_turnip_and_brings_a_harder_one() {
    let mut game = Game::peaceful();
    let shape = game.living();
    let speeds = |game: &Game| ["fleet_speed", "raider_speed"].map(|name| game.get(name));
    let before = speeds(&Game::started());
    for spot in 0..3 {
        game.set_at("patch", spot, 0);
    }
    game.keep_only(&[0]);
    let (x, y) = game.alien(0);
    game.put_thing(0, PEA, x + 4, y + 20);
    game.until("the last hit", |game| game.get("aliens") == 0);
    game.turns(2);
    assert_eq!(game.planted(), 6);
    game.until("the next fleet", |game| {
        game.get("level") == 2 && game.get("mode") == PLAYING
    });
    assert_ne!(game.living(), shape);
    let after = speeds(&game);
    assert!(after[0] > before[0] && after[1] > before[1]);
    assert_eq!(game.score(), 40, "the score is kept");
    assert_eq!(game.planted(), 6);
}

#[test]
fn every_fleet_arrives_whole() {
    let mut game = Game::peaceful();
    for level in 1..=14 {
        assert_eq!(game.get("level"), level);
        let living = game.living();
        assert!(living.len() >= 12, "fleet {level}: {living:?}");
        assert_eq!(living.len(), game.get("aliens") as usize);
        for column in 0..8 {
            let count = living.iter().filter(|&alien| alien % 8 == column).count();
            assert_eq!(count, game.get_at("column_count", column) as usize);
        }
        game.keep_only(&[]);
        game.until("the next", |game| {
            game.get("level") == level + 1 && game.get("mode") == PLAYING
        });
    }
}

#[test]
fn the_game_goes_on_while_the_last_turnip_is_in_the_air() {
    let mut game = Game::peaceful();
    for spot in 0..SPOTS {
        game.set_at("patch", spot, 0);
    }
    game.put_raider(CLIMBING, 60, 60, 3);
    game.turns(20);
    assert_eq!(game.get("mode"), PLAYING, "it is still being carried");
    game.put_thing(0, PEA, 64, 80);
    game.until("it drops", |game| {
        game.get_at("thing_kind", FIRST_TURNIP) == TURNIP
    });
    game.until("the pop ends", |game| game.get("raider_state") == 0);
    assert_eq!(game.get("mode"), PLAYING, "it is still falling");
    game.set("mole_x", 0);
    game.until("the end", |game| game.get("mode") == GAME_OVER);
    let message = game.message();
    assert!(message.contains("NO TURNIPS LEFT"), "{message}");
    assert!(message.contains("000080"), "it shows the score: {message}");
    game.until("the demo", |game| game.get("demo") == 1);
    assert_eq!(game.planted(), 8);
}

// The demo

#[test]
fn left_alone_it_plays_itself() {
    let mut game = Game::demo();
    assert_eq!(game.get("demo"), 1);
    let (mut places, mut rescues, mut falling) = ([false; 256], 0, [false; 2]);
    for _ in 0..60 * 50 {
        game.turns(1);
        places[game.get("mole_x") as usize] = true;
        for raider in 0..2 {
            let kind = game.get_at("thing_kind", FIRST_TURNIP + raider);
            rescues += u32::from(falling[raider as usize] && kind == 0);
            falling[raider as usize] = kind == TURNIP;
        }
    }
    assert_eq!(game.get("demo"), 1);
    let places = places.iter().filter(|&&seen| seen).count();
    assert!(places >= 80, "{places} places");
    assert!(rescues >= 1, "{rescues} rescues");
    assert!(game.score() >= 1000, "{} points", game.score());
}

#[test]
fn fire_or_space_starts_a_game() {
    let mut game = Game::demo();
    game.until("the demo to score", |game| game.score() > 0);
    game.c64.keyboard.press(Key::Space);
    game.turns(3);
    assert_eq!((game.get("demo"), game.score()), (0, 0));
    assert_eq!((game.get("level"), game.planted()), (1, 8));
    assert_eq!(Game::started().get("demo"), 0);
}

// Speed

/// The most the game ever draws at once: a full fleet on the move, two raiders
/// carrying turnips across it, two peas and three drops of slime.
#[test]
fn the_busiest_turn_fits_in_a_frame() {
    let mut slowest = 0;
    for scene in 0..64u8 {
        let mut game = Game::started();
        // Every alien that fits, about to cross into the next tile
        for alien in 0..ALIENS {
            game.set_at("alive", alien, 1);
        }
        game.set("aliens", ALIENS as u8);
        for column in 0..8 {
            game.set_at("column_count", column, 4);
        }
        for row in 0..4 {
            game.set_at("row_stale", row, 2);
            game.set_at("row_top", row, 2 + 2 * row as u8);
        }
        game.set("fleet_speed", 255);
        if scene & 32 != 0 {
            game.set("fleet_way", DOWN);
        }
        // Two raiders low in the fleet, covering as many tiles as they can
        for raider in 0..2 {
            game.set_at("raider_state", raider, CLIMBING);
            game.set_at("raider_kind", raider, 1);
            game.set_at("raider_x", raider, 41 + 25 * raider as u8);
            game.set_at("raider_y", raider, 30 + scene % 32);
            game.set_at("raider_spot", raider, raider as u8);
        }
        game.set("mole_x", 77);
        for thing in 0..THINGS {
            let kind = match thing {
                0..FIRST_SLIME => PEA,
                FIRST_SLIME..FIRST_TURNIP => SLIME,
                _ => 0, // Only once a raider has been shot
            };
            game.set_at("thing_kind", thing, kind);
            game.set_at("thing_x", thing, 4 * (thing as u8 + 9));
            game.set_at("thing_y", thing, 84 + 5 * thing as u8 / 4 * 4);
            game.set_at("thing_time", thing, 0);
        }
        for _ in 0..8 {
            // From when the beam leaves the picture to when the work is done
            let begin = game.address("show_screen");
            game.c64
                .run_until(100_000, |c64| c64.cpu.next_instruction() == Some(begin));
            let from = game.c64.cpu.cycles;
            let end = game.address("turn");
            game.c64
                .run_until(100_000, |c64| c64.cpu.next_instruction() == Some(end));
            slowest = slowest.max(game.c64.cpu.cycles - from);
        }
    }
    // A frame is 19,656. Leave some for shooting and scoring
    assert!(slowest < 18_900, "{slowest} cycles");
}

#[test]
fn it_never_misses_a_frame_in_ten_minutes() {
    let mut game = Game::demo();
    let (frame, turn) = (game.c64.vic.frame, 10 * 60 * 50);
    game.turns(turn);
    assert_eq!(game.c64.vic.frame - frame, turn as u64);
}

// Drawing

/// Everything on the screen is either moving, or belongs where it is.
#[test]
fn nothing_leaves_a_trail() {
    const BLANK: u8 = 0x20;
    const FIRST_SPARE: u8 = 0x80;
    const MAP_WIDTH: usize = 26;
    let mut game = Game::demo();
    for turn in 0..4000 {
        game.turns(1);
        // The screen it just finished, which the next turn shows
        let screen = (game.get("hidden") as usize) << 8;
        let mut expected = [BLANK; 21 * 40];
        for row in 0..4 {
            let top = game.get_at("row_top", row) as usize;
            // Can be off to the left, where the map is blank
            let left = (game.get_at("row_x", row) / 4) as isize - 24 - 1;
            for (line, down) in [(top, 0), (top + 1, MAP_WIDTH)] {
                for column in 0..MAP_WIDTH {
                    let from = row as usize * 2 * MAP_WIDTH + down + column;
                    let tile = game.get_at("fleet_map", from as u16);
                    let at = (line * 40) as isize + left + column as isize;
                    if tile != BLANK {
                        assert!((0..40).contains(&(left + column as isize)));
                        expected[at as usize] = tile;
                    }
                }
            }
        }
        let mut moving = 0;
        for (at, &tile) in expected.iter().enumerate().skip(40) {
            let shown = game.c64.ram[screen + at];
            if shown >= FIRST_SPARE {
                moving += 1;
            } else {
                assert_eq!(shown, tile, "turn {turn}, tile {at}");
            }
        }
        assert!(moving <= 6 + 2 * 9 + 7 * 2, "turn {turn}: {moving}");
        for spot in 0..SPOTS {
            let shown = game.c64.ram[screen + 21 * 40 + 5 * spot as usize + 1];
            let turnip = game.get_at("patch", spot) == 1;
            assert_eq!(
                shown,
                if turnip { 0x5C } else { 0x60 },
                "turn {turn}, spot {spot}"
            );
        }
    }
}

/// Wherever a thing is within the grid of tiles, all of it shows.
#[test]
fn things_are_drawn_whole_at_every_offset() {
    // How many pixels aren't sky, below the fleet, once a frame is drawn
    let pixels = |game: &mut Game| {
        game.c64.run_until(20_000, |c64| c64.vic.line == 251);
        let rows = game.c64.vic.picture.chunks(384).skip(35 + 80).take(60);
        rows.flatten().filter(|&&color| color != 0).count()
    };
    let mut game = Game::peaceful();
    game.keep_only(&[]);
    game.set("mode", 1); // Between fleets, so nothing else happens
    game.set("pause", 255);
    game.set("raider_speed", 0);
    for (state, thing) in [(CLIMBING, 0), (POPPED, 0), (0, PEA), (0, TURNIP)] {
        let mut counts = vec![];
        for offset in 0..32 {
            let (x, y) = (60 + offset % 4, 80 + offset / 4);
            game.clear_things();
            game.set("raider_state", 0);
            game.set("pause", 255);
            game.turns(3);
            assert_eq!(pixels(&mut game), 0);
            game.set("turns", 0); // So that it doesn't flap
            game.put_raider(state, x, y, 0);
            if thing != 0 {
                // Peas fly up, and only ever by half a tile
                let y = if thing == PEA { y / 4 * 4 + 20 } else { y };
                let slot = if thing == PEA { 0 } else { FIRST_TURNIP };
                game.put_thing(slot, thing, x, y);
            }
            game.turns(3);
            counts.push(pixels(&mut game));
        }
        assert!(counts[0] > 0, "state {state}, thing {thing}: {counts:?}");
        assert!(
            counts.iter().all(|&count| count == counts[0]),
            "state {state}, thing {thing}: {counts:?}"
        );
    }
}

/// There is only one picture of it, so it has to land on a tile.
#[test]
fn a_squashed_turnip_looks_the_same_wherever_it_lands() {
    let mut pictures = vec![];
    for x in 100..108 {
        let mut game = Game::peaceful();
        game.set("mole_x", 0);
        game.put_thing(FIRST_TURNIP, TURNIP, x, 156);
        game.until("it lands", |game| {
            game.get_at("thing_kind", FIRST_TURNIP) == SPLAT
        });
        let landed = game.get_at("thing_x", FIRST_TURNIP);
        assert!(landed.abs_diff(x) <= 4, "{x} became {landed}");
        game.turns(3);
        game.c64.run_until(20_000, |c64| c64.vic.line == 251);
        // The line of tiles above the soil, from the splat's left side
        let left = 32 + 2 * landed as usize;
        let rows = game.c64.vic.picture.chunks(384).skip(35 + 160).take(8);
        let picture: Vec<_> = rows.map(|row| row[left..left + 8].to_vec()).collect();
        let drawn = picture.iter().flatten().filter(|&&color| color != 0);
        assert_eq!(drawn.count(), 20, "at {landed}: {picture:?}");
        pictures.push(picture);
    }
    assert!(pictures.iter().all(|picture| *picture == pictures[0]));
}

/// It draws on the screen that isn't showing. The one that is, and the shapes of
/// the fleet, only change while the beam is away.
#[test]
fn nobody_sees_it_draw() {
    const FLEET_SHAPES: std::ops::Range<u16> = 0x3200..0x32C0;
    let mut game = Game::demo();
    for _ in 0..600 * 19656 {
        let cycle = game.c64.tick();
        let line = game.c64.vic.line;
        if !cycle.is_write || !(51..=250).contains(&line) {
            continue;
        }
        assert!(!FLEET_SHAPES.contains(&cycle.address), "line {line}");
        // Between the line of text at the top and the one at the bottom
        let showing = (game.c64.vic.registers[0x18] as u16 >> 4) * 0x400;
        let playing_area = showing + 40..showing + 24 * 40;
        assert!(
            !playing_area.contains(&cycle.address),
            "{:04x} changed at line {line}",
            cycle.address
        );
    }
}

/// The background changes color out of sight, in the border.
#[test]
fn the_sky_meets_the_soil_in_a_straight_line() {
    const BLACK: u8 = 0;
    let mut game = Game::demo();
    game.turns(200);
    for _ in 0..200 {
        game.turns(1);
        let picture = &game.c64.vic.picture;
        // The text area starts 32 pixels across, and 35 lines down
        let row = |line: usize| &picture[(35 + line) * 384 + 32..][..320];
        let sky = row(167).iter().filter(|&&color| color == BLACK).count();
        let soil = row(168).iter().filter(|&&color| color == BLACK).count();
        assert!(sky > 280 && soil == 0, "{sky} and {soil}");
    }
}

// An ordinary program

#[test]
fn it_needs_no_system_software_sprites_or_sound() {
    let play = |roms: Roms| {
        let mut c64 = C64::new(roms);
        c64.load_program(TURNIP_PATROL.file).unwrap();
        // Compare by the game's own clock: with ROMs, it starts mid-frame
        let turns = TURNIP_PATROL.address_of("turns").unwrap();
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
fn the_same_moves_give_the_same_game() {
    let play = || {
        let mut game = Game::started();
        // A made-up but fixed series of moves
        let mut seed = 12345u32;
        for _ in 0..200 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let stick = &mut game.c64.joystick2;
            stick.left = seed >> 16 & 3 == 0;
            stick.right = seed >> 16 & 3 == 1;
            stick.down = seed >> 16 & 7 == 2;
            stick.fire = seed >> 19 & 1 == 0;
            game.turns(1 + (seed >> 20) % 15);
        }
        game
    };
    let (first, second) = (play(), play());
    assert_eq!(first.score(), second.score());
    assert!(first.score() > 0);
    assert!(first.c64 == second.c64, "every byte and chip is the same");
}
