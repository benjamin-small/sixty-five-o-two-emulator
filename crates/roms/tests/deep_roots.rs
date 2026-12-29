//! Deep Roots, played by controller and checked against its rules. The tests look
//! at the game's own variables by name, and sometimes change them to set a scene.

use std::collections::{HashSet, VecDeque};

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::{Buttons, Nes};
use emu6502_roms::DEEP_ROOTS;

// From the game's variables.inc and region.inc
const TITLE: u8 = 0;
const PLAYING: u8 = 1;
const DEMO: u8 = 2;
const ENDING: u8 = 3;
const FLOOR: u8 = 0;
const WALL: u8 = 2;
const SOIL: u8 = 3;
const THING: u8 = 4;
const SEED: u8 = 5;
const BURIED: u8 = 6;
const RIGHT: u8 = 0;
const LEFT: u8 = 1;
const DOWN: u8 = 2;
const UP: u8 = 3;
const COLUMNS: usize = 16;
const ROWS: usize = 13;
const SCREENS: usize = 16;

struct Game(Nes);

impl Game {
    /// The title, on a cartridge nobody has played.
    fn title() -> Self {
        let mut game = Self(Nes::new(Cartridge::from_file(DEEP_ROOTS.file).unwrap()));
        game.until("the title", |game| {
            game.get("mode") == TITLE && game.get("showing") == 1
        });
        game
    }

    /// A new game, on its first screen.
    fn started() -> Self {
        let mut game = Self::title();
        game.press(|buttons| buttons.start = true);
        game.until("play", Self::is_playing);
        game
    }

    /// The same without any creatures to get in the way.
    fn peaceful() -> Self {
        let mut game = Self::started();
        game.set("creatures", 0);
        game
    }

    fn is_playing(&self) -> bool {
        self.get("mode") == PLAYING && self.get("showing") == 1
    }

    fn at(name: &str) -> u16 {
        DEEP_ROOTS
            .address_of(name)
            .unwrap_or_else(|| panic!("nothing is called {name}"))
    }

    fn get(&self, name: &str) -> u8 {
        self.0.peek(Self::at(name))
    }

    fn set(&mut self, name: &str, value: u8) {
        self.0.poke(Self::at(name), value);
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
        for _ in 0..600 {
            if done(self) {
                return;
            }
            self.frame();
        }
        panic!("ten seconds went by without {what}");
    }

    /// Hold a button for a moment, then let go.
    fn press(&mut self, change: impl Fn(&mut Buttons)) {
        change(&mut self.0.controller1.buttons);
        self.frames(3);
        self.0.controller1.buttons = Buttons::default();
    }

    fn hold(&mut self, way: u8) {
        let buttons = &mut self.0.controller1.buttons;
        *buttons = Buttons::default();
        match way {
            RIGHT => buttons.right = true,
            LEFT => buttons.left = true,
            DOWN => buttons.down = true,
            _ => buttons.up = true,
        }
    }

    /// Go one cell, or turn to face it if it can't be walked on.
    fn step(&mut self, way: u8) {
        self.until("the mole standing still", |game| {
            game.get("walked") == 0 && game.get("digging") == 0 && game.is_playing()
        });
        self.hold(way);
        self.frames(2);
        self.0.controller1.buttons = Buttons::default();
        self.until("the step", |game| {
            game.get("walked") == 0 && game.get("showing") == 1
        });
    }

    fn dig(&mut self) {
        self.press(|buttons| buttons.a = true);
        self.until("the digging", |game| game.get("digging") == 0);
        self.frame();
    }

    fn cell(&self) -> (u8, u8) {
        (self.get("cell_x"), self.get("cell_y"))
    }

    /// Put the mole somewhere, with something in front of it.
    fn place(&mut self, x: u8, y: u8) {
        self.set("cell_x", x);
        self.set("cell_y", y);
        self.set("walked", 0);
        self.frame();
    }

    fn room(&self, x: u8, y: u8) -> u8 {
        self.0
            .peek(Self::at("room") + y as u16 * COLUMNS as u16 + x as u16)
    }

    fn set_room(&mut self, x: u8, y: u8, what: u8) {
        self.0.poke(
            Self::at("room") + y as u16 * COLUMNS as u16 + x as u16,
            what,
        );
    }
}

/// The whole world, read from the cartridge's banks.
fn world() -> Vec<Vec<u8>> {
    let cartridge = Cartridge::from_file(DEEP_ROOTS.file).unwrap();
    let mut world = vec![vec![0u8; 4 * COLUMNS]; 4 * ROWS];
    for region in 0..4 {
        let maps = DEEP_ROOTS.address_of(&format!("{region}:maps")).unwrap();
        let maps = &cartridge.prg_rom[region * 0x4000 + maps as usize - 0x8000..];
        for (index, &kind) in maps[..4 * COLUMNS * ROWS].iter().enumerate() {
            let (screen, cell) = (index / (COLUMNS * ROWS), index % (COLUMNS * ROWS));
            let row = (region / 2 * 2 + screen / 2) * ROWS + cell / COLUMNS;
            let column = (region % 2 * 2 + screen % 2) * COLUMNS + cell % COLUMNS;
            world[row][column] = kind;
        }
    }
    world
}

#[test]
fn every_seed_can_be_reached() {
    let world = world();
    let (mut seen, mut next) = (HashSet::new(), VecDeque::from([(7usize, 6usize)]));
    let mut seeds = 0;
    while let Some((x, y)) = next.pop_front() {
        if !seen.insert((x, y)) || matches!(world[y][x], WALL | THING) {
            continue;
        }
        seeds += u32::from(matches!(world[y][x], SEED | BURIED));
        // The edge of the world is all wall, so these never go past it.
        next.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    assert_eq!(seeds, 8);
    let all = world.iter().flatten();
    let all = all.filter(|cell| matches!(**cell, SEED | BURIED)).count();
    assert_eq!(all, 8);
}

/// The game's table of which screen has which seed agrees with the maps.
#[test]
fn each_seed_is_its_own() {
    let game = Game::title();
    let world = world();
    let mut bits = 0u8;
    for screen in 0..SCREENS {
        let (left, top) = (screen % 4 * COLUMNS, screen / 4 * ROWS);
        let rows = world[top..top + ROWS].iter();
        let cells = rows.flat_map(|row| &row[left..left + COLUMNS]);
        let seeds = cells.filter(|cell| matches!(**cell, SEED | BURIED)).count();
        let bit = game.0.peek(Game::at("seed_here") + screen as u16);
        assert_eq!(seeds as u32, bit.count_ones(), "screen {screen}");
        assert_eq!(bits & bit, 0);
        bits |= bit;
    }
    assert_eq!(bits, 0xFF);
}

#[test]
fn walks_from_cell_to_cell_and_is_stopped_by_walls() {
    let mut game = Game::peaceful();
    assert_eq!(game.cell(), (7, 6));
    game.step(DOWN);
    assert_eq!(game.cell(), (7, 7));
    game.set_room(6, 7, WALL);
    game.step(LEFT);
    assert_eq!((game.cell(), game.get("facing")), ((7, 7), LEFT));
    game.set_room(6, 7, FLOOR);
    game.step(LEFT);
    assert_eq!(game.cell(), (6, 7));
    // It moves smoothly in between.
    game.hold(UP);
    let start = game.get("mole_y");
    game.frames(5);
    let moved = start - game.get("mole_y");
    assert!((4..=10).contains(&moved), "{moved}");
}

#[test]
fn digs_through_soil_and_the_tunnel_stays() {
    let mut game = Game::peaceful();
    // Through the soil on the way to the roots, and out of the garden
    game.set("screen", 1);
    game.set("cell_x", 13);
    game.step(RIGHT);
    game.step(RIGHT);
    assert_eq!(game.cell(), (15, 6));
    game.step(RIGHT);
    assert_eq!(game.get("screen"), 2);
}

#[test]
fn each_region_is_in_a_bank_of_its_own() {
    let mut game = Game::peaceful();
    for (screen, bank) in [(0, 0), (2, 1), (8, 2), (10, 3), (15, 3), (5, 0)] {
        // Come in from the left, through a gap
        let from = if screen % 4 == 0 {
            screen + 1
        } else {
            screen - 1
        };
        let (way, edge) = if screen % 4 == 0 {
            (LEFT, 0)
        } else {
            (RIGHT, 15)
        };
        game.set("screen", from);
        game.set("cell_x", edge);
        game.set("walked", 0);
        game.0.cartridge.switches.clear();
        let was = game.get("bank");
        game.step(way);
        assert_eq!(game.get("screen"), screen);
        assert_eq!(game.get("bank"), bank);
        assert_eq!(game.0.cartridge.program_windows()[1].bank, bank as usize);
        // Going from one region to another takes one switch, and staying none.
        let switches: Vec<_> = game.0.cartridge.switches.iter().collect();
        assert_eq!(switches.len(), usize::from(was != bank));
        if let Some(switch) = switches.first() {
            let routine = Game::at("choose_bank");
            assert!((routine..routine + 24).contains(&switch.instruction));
        }
        // And the shapes are the region's own.
        let shapes = DEEP_ROOTS.address_of(&format!("{bank}:shapes")).unwrap();
        for byte in 0..320 {
            assert_eq!(
                game.0.cartridge.chr_ram[0x400 + byte],
                game.0.peek(shapes + byte as u16)
            );
        }
    }
}

#[test]
fn a_buried_seed_is_dug_up_and_taken() {
    let mut game = Game::peaceful();
    game.set("screen", 5);
    game.set("cell_x", 0);
    game.step(LEFT); // To screen 4, and back again into 5
    game.step(RIGHT);
    assert_eq!(game.get("screen"), 5);
    game.set("creatures", 0);
    let spot = (0..COLUMNS * ROWS).find(|&at| {
        let (x, y) = ((at % COLUMNS) as u8, (at / COLUMNS) as u8);
        game.room(x, y) == BURIED
    });
    let spot = spot.expect("this screen has a buried seed");
    let (x, y) = ((spot % COLUMNS) as u8, (spot / COLUMNS) as u8);
    game.place(x - 1, y);
    game.step(RIGHT);
    assert_eq!(game.cell(), (x - 1, y), "soil is in the way");
    game.dig();
    assert_eq!(game.room(x, y), SEED);
    assert_eq!(game.get("found"), 0);
    game.step(RIGHT);
    assert_eq!(game.get("found"), 0b100);
    assert_eq!(game.room(x, y), FLOOR);
    game.frames(2);
    // The number at the top is right, and so is the picture of the cell.
    assert_eq!(game.0.ppu.peek_memory(&game.0.cartridge, 0x2058), b'1');
    let tile = 0x2080 + y as u16 * 64 + x as u16 * 2;
    assert_eq!(game.0.ppu.peek_memory(&game.0.cartridge, tile), 64);

    // It is still gone after leaving and coming back.
    let screen = game.get("screen");
    game.set("cell_x", 0);
    game.set("walked", 0);
    game.step(LEFT);
    game.step(RIGHT);
    assert_eq!(game.get("screen"), screen);
    assert_eq!(game.room(x, y), FLOOR);
}

#[test]
fn a_creature_sends_the_mole_back_to_where_it_came_in() {
    let mut game = Game::started();
    game.step(DOWN);
    game.step(DOWN);
    assert_eq!(game.cell(), (7, 8));
    let (x, y) = (game.get("mole_x"), game.get("mole_y"));
    game.set("creature_x", x);
    game.set("creature_y", y);
    game.until("a bump", |game| game.get("bumped") > 0);
    game.until("the start", |game| game.get("bumped") == 0);
    assert_eq!(game.cell(), (7, 6));
    assert_eq!(game.get("mode"), PLAYING);
}

#[test]
fn creatures_stay_out_of_walls_and_on_their_screen() {
    let world = world();
    for screen in 0..SCREENS as u8 {
        let mut game = Game::started();
        // Come in from beside it, then keep the mole out of the way
        let left_side = screen % 4 == 0;
        game.set("screen", if left_side { screen + 1 } else { screen - 1 });
        game.set("cell_x", if left_side { 0 } else { 15 });
        game.step(if left_side { LEFT } else { RIGHT });
        assert_eq!(game.get("screen"), screen);
        let creatures = game.get("creatures");
        assert!(creatures > 0, "screen {screen}");
        let flies = game.get("region") == 3;
        let mut moved = false;
        for turn in 0..600 {
            game.set("mole_y", 250);
            game.set("bumped", 0);
            game.frame();
            for creature in 0..creatures as u16 {
                let x = game.0.peek(Game::at("creature_x") + creature) as usize;
                let y = game.0.peek(Game::at("creature_y") + creature) as usize;
                assert!(x <= 15 * 16 && y <= 12 * 16, "screen {screen}: {x}, {y}");
                moved |= turn > 0 && (!x.is_multiple_of(16) || !y.is_multiple_of(16));
                let (column, row) = ((x + 8) / 16, (y + 8) / 16);
                let cell =
                    world[screen as usize / 4 * ROWS + row][screen as usize % 4 * COLUMNS + column];
                assert!(
                    flies || !matches!(cell, WALL | SOIL | THING | BURIED),
                    "screen {screen}, turn {turn}: in {cell} at {column}, {row}"
                );
            }
        }
        assert!(moved, "screen {screen}");
    }
}

#[test]
fn a_game_is_kept_by_the_battery() {
    let mut game = Game::peaceful();
    game.set("found", 0b0000_0101);
    game.set("cell_x", 15);
    game.step(RIGHT);
    assert_eq!(game.get("screen"), 1);
    // Dig somewhere, so that there is a tunnel to keep
    let world = world();
    let soil = (0..ROWS * COLUMNS)
        .find(|at| {
            let (x, y) = (at % COLUMNS, at / COLUMNS);
            x > 0 && world[y][COLUMNS + x] == SOIL
        })
        .map(|at| ((at % COLUMNS) as u8, (at / COLUMNS) as u8));
    if let Some((x, y)) = soil {
        game.place(x - 1, y);
        game.step(RIGHT);
        game.dig();
        assert_eq!(game.room(x, y), FLOOR);
    }
    let saved = game.0.cartridge.saved_memory().unwrap().to_vec();

    // A new console, with only that memory
    let mut game = Game::title();
    assert!(game.0.cartridge.restore_memory(&saved));
    game.0.switch_off_and_on();
    game.until("the title", |game| {
        game.get("mode") == TITLE && game.get("showing") == 1
    });
    game.press(|buttons| buttons.start = true);
    game.until("play", Game::is_playing);
    assert_eq!((game.get("screen"), game.get("found")), (1, 0b101));
    if let Some((x, y)) = soil {
        assert_eq!(game.room(x, y), FLOOR);
    }

    // Or start over instead
    game.0.switch_off_and_on();
    game.until("the title", |game| {
        game.get("mode") == TITLE && game.get("showing") == 1
    });
    game.press(|buttons| buttons.select = true);
    game.until("play", Game::is_playing);
    assert_eq!((game.get("screen"), game.get("found")), (0, 0));
}

#[test]
fn the_last_seed_ends_the_game() {
    let mut game = Game::peaceful();
    game.set("found", 0b1111_1101);
    game.set("screen", 2);
    game.set("cell_x", 15);
    game.step(RIGHT);
    assert_eq!(game.get("screen"), 3);
    game.set("creatures", 0);
    let spot = (0..COLUMNS * ROWS)
        .find(|&at| game.room((at % COLUMNS) as u8, (at / COLUMNS) as u8) == SEED)
        .unwrap();
    let (x, y) = ((spot % COLUMNS) as u8, (spot / COLUMNS) as u8);
    game.set_room(x, y + 1, FLOOR);
    game.place(x, y + 1);
    game.hold(UP);
    game.until("the ending", |game| game.get("mode") == ENDING);
    game.0.controller1.buttons = Buttons::default();
    game.until("a picture", |game| game.get("showing") == 1);
    game.frames(60);
    assert_eq!(game.get("mode"), ENDING);
    game.press(|buttons| buttons.start = true);
    game.until("the title", |game| game.get("mode") == TITLE);
}

#[test]
fn plays_by_itself_and_leaves_a_saved_game_alone() {
    let mut game = Game::started();
    let saved = game.0.cartridge.saved_memory().unwrap()[..0x300].to_vec();
    game.0.switch_off_and_on();
    game.until("the demo", |game| game.get("mode") == DEMO);
    let mut banks = Vec::new();
    let mut found = 0;
    for _ in 0..60 * 60 {
        game.frame();
        if game.get("mode") != DEMO {
            break;
        }
        assert_eq!(game.get("bumped"), 0, "the demo goes wrong");
        banks.push(game.get("bank"));
        found = game.get("found");
    }
    assert_eq!(game.get("mode"), TITLE, "it comes to an end");
    banks.dedup();
    assert_eq!(banks, [0, 1, 3], "it goes through three regions");
    assert_eq!(found.count_ones(), 2);
    assert_eq!(game.0.cartridge.saved_memory().unwrap()[..0x300], saved);
}

#[test]
fn a_button_stops_the_demo() {
    let mut game = Game::title();
    // Once it has taken a step, since it isn't listening while it draws a screen
    game.until("the demo", |game| {
        game.get("mode") == DEMO && game.get("walked") > 0
    });
    game.press(|buttons| buttons.b = true);
    game.until("the title", |game| game.get("mode") == TITLE);
}

/// Everything sent to the video chip has to be sent while it isn't drawing.
#[test]
fn never_disturbs_the_picture() {
    let mut game = Game::title();
    game.until("the demo", |game| game.get("mode") == DEMO);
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
