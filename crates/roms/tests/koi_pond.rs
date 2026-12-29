//! Koi Pond, watched and played with by joystick. The tests look at what the
//! video chip says it showed, and at the program's own variables by name.

use emu6502_c64::{Key, Machine, Roms, SpriteShown, C64, WIDTH};
use emu6502_roms::{open_roms, KOI_POND};

const BLACK: u8 = 0;
const BLUE: u8 = 6;

const KOI: u16 = 12;
/// The sprites that show koi. Before them are the duckling and its ripple.
const KOI_SPRITES: std::ops::Range<u8> = 2..8;
const DUCKLING: u8 = 0;

/// Lines of the picture, as the video chip counts them.
const REFLECTION: std::ops::Range<u16> = 99..139;
const POND: std::ops::Range<u16> = 139..251;
const BELOW_PICTURE: u16 = 251;
/// The first line of the frame that is in `picture`.
const FIRST_LINE: u16 = 16;

/// The most cycles a turn may take, of the 19,656 in a frame. There are about
/// 9,800 from the end of the picture until the beam reaches the reflection.
const BUDGET: u64 = 5_500;

struct Pond {
    c64: C64,
}

impl Pond {
    /// The pond once it has been painted, a turn after the first one.
    fn new() -> Self {
        Self::on(Roms::default())
    }

    fn on(roms: Roms) -> Self {
        Self::from(C64::new(roms))
    }

    fn from(mut c64: C64) -> Self {
        c64.load_program(KOI_POND.file).unwrap();
        let mut pond = Pond { c64 };
        let turn = pond.address("turn");
        pond.c64
            .run_until(5_000_000, |c64| c64.cpu.next_instruction() == Some(turn));
        while pond.get("turns") < 3 {
            pond.turns(1);
        }
        pond
    }

    fn address(&self, name: &str) -> u16 {
        KOI_POND
            .address_of(name)
            .unwrap_or_else(|| panic!("the pond has no {name}"))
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

    /// Run some turns, each a 50th of a second. This stops as the beam leaves the
    /// picture, so all of it has been drawn and the next turn is about to start.
    fn turns(&mut self, count: u32) {
        for _ in 0..count {
            self.run_to_line(0);
            self.run_to_line(BELOW_PICTURE);
        }
    }

    fn run_to_line(&mut self, line: u16) {
        self.c64.run_until(20_000, |c64| c64.vic.line == line);
    }

    /// Where a koi is, from the left and the top.
    fn koi(&self, koi: u16) -> (i32, i32) {
        let x = self.get_at("koi_x", koi) as i32 + 256 * self.get_at("koi_x_high", koi) as i32;
        (x, self.get_at("koi_y", koi) as i32)
    }

    fn put_koi(&mut self, koi: u16, x: u16, y: u8) {
        self.set_at("koi_x", koi, x as u8);
        self.set_at("koi_x_high", koi, (x >> 8) as u8);
        self.set_at("koi_y", koi, y);
    }

    fn duckling(&self) -> (i32, i32) {
        let x = self.get("duck_x") as i32 + 256 * self.get("duck_x_high") as i32;
        (x, self.get("duck_y") as i32)
    }

    fn put_duckling(&mut self, x: u16, y: u8) {
        self.set("duck_x", x as u8);
        self.set("duck_x_high", (x >> 8) as u8);
        self.set("duck_y", y);
        self.set("duck_speed_x", 0);
        self.set("duck_speed_y", 0);
    }

    /// Keep the duckling where it is, as if someone had just let go of the stick.
    fn hold_duckling(&mut self) {
        self.set("quiet", 0);
    }

    /// If any dot of a koi is on a dot of the duckling, or right next to one. Either
    /// may have moved a pixel since the video chip saw them.
    fn is_touched(&self, koi: u16) -> bool {
        let dots = |shape: u8, (x, y): (i32, i32)| -> Vec<(i32, i32)> {
            let shape = &self.c64.ram[0x4000 + shape as usize * 64..][..63];
            let is_on = |&(column, row): &(usize, usize)| {
                // Two bits for each pair of dots, and both are 0 where it is see-through
                (shape[row * 3 + column / 8] << (column % 8 / 2 * 2)) & 0b1100_0000 != 0
            };
            (0..21)
                .flat_map(|row| (0..24).map(move |column| (column, row)))
                .filter(is_on)
                .map(|(column, row)| (x + column as i32, y + row as i32))
                .collect()
        };
        let duckling = dots(self.get("duck_shape"), self.duckling());
        dots(self.get_at("koi_shape", koi), self.koi(koi))
            .iter()
            .any(|(x, y)| {
                duckling
                    .iter()
                    .any(|(other_x, other_y)| (x - other_x).abs() <= 1 && (y - other_y).abs() <= 1)
            })
    }

    /// Every sprite in this picture.
    fn shown(&self) -> &[SpriteShown] {
        &self.c64.vic.sprites_shown
    }

    /// The colors on a line of the picture.
    fn line(&self, line: u16) -> &[u8] {
        let start = (line - FIRST_LINE) as usize * WIDTH;
        &self.c64.vic.picture[start..start + WIDTH]
    }
}

// The koi

/// A sprite that is changed while the beam is on it shows half of one thing and
/// half of another.
#[test]
fn twelve_koi_swim_whole_though_there_are_eight_sprites() {
    let mut pond = Pond::new();
    for turn in 0..1000 {
        pond.turns(1);
        let shown = |number| pond.shown().iter().filter(move |it| it.number == number);
        for sprite in KOI_SPRITES {
            let lines: Vec<_> = shown(sprite).map(|it| it.line).collect();
            assert_eq!(lines.len(), 2, "sprite {sprite} on turn {turn}");
            assert!(lines[0] + 21 < lines[1], "the lower one is later");
        }
        assert_eq!(shown(DUCKLING).count(), 1);
        for it in pond.shown() {
            assert!(!it.changed && it.lines == 21, "turn {turn}: {it:?}");
            assert!(POND.contains(&(it.line + 1)) && POND.contains(&(it.line + 21)));
        }
    }
}

#[test]
fn koi_glide_a_pixel_at_a_time_and_stay_in_the_pond() {
    let mut pond = Pond::new();
    let mut seen_everywhere = [false; 16];
    let mut before: Vec<_> = (0..KOI).map(|koi| pond.koi(koi)).collect();
    for turn in 0..4000 {
        // Out of the way, so that none of them is in a hurry
        pond.hold_duckling();
        pond.put_duckling(172, 0);
        pond.turns(1);
        for koi in 0..KOI {
            let (x, y) = pond.koi(koi);
            let (old_x, old_y) = before[koi as usize];
            let what = format!("koi {koi} on turn {turn}, at {x}, {y}");
            assert!((x - old_x).abs() <= 1 && (y - old_y).abs() <= 1, "{what}");
            assert!((8..=336).contains(&x), "{what}");
            let heights = if koi < 6 { 138..=168 } else { 199..=229 };
            assert!(heights.contains(&y), "{what}");
            seen_everywhere[(x / 22) as usize] = true;
            before[koi as usize] = (x, y);
        }
    }
    assert!(
        seen_everywhere[1..15].iter().all(|&it| it),
        "{seen_everywhere:?}"
    );
}

#[test]
fn koi_turn_little_by_little() {
    let mut pond = Pond::new();
    let mut last = pond.get_at("koi_heading", 0);
    let mut turned = 0;
    for _ in 0..3000 {
        pond.hold_duckling();
        pond.put_duckling(172, 0);
        pond.turns(1);
        let now = pond.get_at("koi_heading", 0);
        let by = now.wrapping_sub(last) & 7;
        assert!([0, 1, 7].contains(&by), "from {last} to {now}");
        turned += u32::from(by != 0);
        last = now;
    }
    assert!(turned > 10, "{turned}");
}

#[test]
fn koi_pass_under_the_lily_pads() {
    let mut pond = Pond::new();
    // The middle of the pad that the first koi is put on
    let (x, y) = (160, 144);
    let pad = |pond: &Pond| -> Vec<u8> {
        let lines = y + 5..y + 9;
        let line = |line| pond.line(line)[x + 16..x + 28].to_vec();
        lines.flat_map(line).collect()
    };
    let koi_shows = |pond: &Pond| {
        pond.shown()
            .iter()
            .any(|it| it.number == 2 && it.behind && it.seen)
    };
    let empty = pad(&pond);
    assert!(
        empty.iter().all(|color| [5, 13].contains(color)),
        "green: {empty:?}"
    );
    pond.put_koi(0, x as u16, y as u8);
    pond.turns(2);
    assert!(koi_shows(&pond));
    assert_eq!(pad(&pond), empty, "the koi is under it");

    // The same koi in the same place, but in front of the picture.
    pond.run_to_line(POND.start - 5);
    pond.c64.poke(0xD01B, 0);
    pond.run_to_line(BELOW_PICTURE);
    assert_ne!(pad(&pond), empty);
}

// The duckling

/// Put the duckling on a koi, alone in its half of the pond.
fn nudge(koi: u16, off: (i32, i32)) -> Pond {
    let mut pond = Pond::new();
    for other in 0..KOI {
        let far = if other % 6 < 3 { 40 } else { 290 };
        let y = if other < 6 { 140 } else { 220 };
        pond.put_koi(other, far, y);
    }
    let y = if koi < 6 { 155 } else { 212 };
    pond.put_koi(koi, 180, y);
    pond.hold_duckling();
    pond.put_duckling((180 + off.0) as u16, (y as i32 + off.1) as u8);
    pond
}

#[test]
fn a_koi_that_is_touched_darts_away() {
    // Once in each half, and from each side
    for koi in [1, 4, 7, 11] {
        for off in [(8, 4), (-8, 4), (8, -4), (-8, -4)] {
            let mut pond = nudge(koi, off);
            let (start, _) = pond.koi(koi);
            pond.turns(3);
            assert!(pond.get_at("koi_hurry", koi) > 0, "koi {koi} from {off:?}");
            let others = (0..KOI).filter(|&it| it != koi);
            assert_eq!(others.map(|it| pond.get_at("koi_hurry", it)).max(), Some(0));
            pond.hold_duckling();
            pond.turns(40);
            let moved = pond.koi(koi).0 - start;
            assert!(
                moved.signum() == -off.0.signum() && moved.abs() > 30,
                "{moved} from {off:?}"
            );
            pond.turns(60);
            assert_eq!(
                pond.get_at("koi_hurry", koi),
                0,
                "and then it is calm again"
            );
        }
    }
}

#[test]
fn koi_dont_startle_each_other() {
    let mut pond = Pond::new();
    // A pair on top of each other, and the duckling with only its own ripple
    pond.put_koi(2, 100, 150);
    pond.put_koi(3, 104, 152);
    pond.hold_duckling();
    pond.put_duckling(250, 199);
    pond.set("ring_age", 1);
    pond.run_to_line(180);
    assert_eq!(
        pond.c64.peek(0xD01E) & 0b0011_0000,
        0b0011_0000,
        "the chip saw them"
    );
    pond.turns(5);
    assert_eq!(
        (pond.get_at("koi_hurry", 2), pond.get_at("koi_hurry", 3)),
        (0, 0)
    );
}

/// The duckling is always on its own ripple, so the chip always says it touches
/// something. Koi that touch the ripple, or each other, are named as well.
#[test]
fn koi_that_only_touch_something_else_nearby_stay_calm() {
    let mut pond = nudge(8, (0, 0));
    for (koi, x) in [(8, 203), (9, 205)] {
        pond.put_koi(koi, x, 215);
        for name in ["koi_heading", "koi_goal"] {
            pond.set_at(name, koi, 6); // Up, which is narrow
        }
        pond.set_at("koi_part", koi, 0);
    }
    pond.put_duckling(180, 212);
    for (name, value) in [("ring_x", 184), ("ring_y", 212), ("ring_age", 20)] {
        pond.set(name, value);
    }
    pond.turns(1);
    assert!(!pond.is_touched(8) && !pond.is_touched(9));
    let named = pond.c64.peek(0xD01E);
    assert_eq!(named & 0b11_0011, 0b11_0011, "{named:08b}");
    pond.turns(1);
    for koi in [8, 9] {
        assert_eq!(pond.get_at("koi_hurry", koi), 0, "koi {koi}");
    }
}

#[test]
fn every_koi_that_darts_away_was_touched() {
    let mut pond = Pond::new();
    let mut startled = 0;
    for turn in 0..12_000 {
        // Round and round, among all of them
        let stick = &mut pond.c64.joystick2;
        let way = turn / 45 % 8;
        stick.right = way < 3;
        stick.down = [1, 5].contains(&way);
        stick.left = (4..7).contains(&way);
        stick.up = [3, 7].contains(&way);
        let calm: Vec<_> = (0..KOI)
            .filter(|&koi| pond.get_at("koi_hurry", koi) == 0)
            .collect();
        let touched: Vec<_> = calm.iter().map(|&koi| pond.is_touched(koi)).collect();
        pond.turns(1);
        for (&koi, touched) in calm.iter().zip(touched) {
            if pond.get_at("koi_hurry", koi) > 0 {
                startled += 1;
                assert!(touched, "koi {koi} on turn {turn}");
            }
        }
    }
    assert!(startled > 20, "{startled}");
}

/// It looks closely at only one koi a turn, so it may take a few.
#[test]
fn every_koi_that_is_touched_soon_darts_away() {
    let mut pond = Pond::new();
    for koi in 0..6 {
        pond.put_koi(koi, 180, 155);
    }
    pond.hold_duckling();
    pond.put_duckling(180, 155);
    let mut waited = [0; KOI as usize];
    for _ in 0..30 {
        for koi in 0..KOI {
            let calm = pond.get_at("koi_hurry", koi) == 0;
            let waits = &mut waited[koi as usize];
            *waits = if calm && pond.is_touched(koi) {
                *waits + 1
            } else {
                0
            };
            assert!(*waits <= 8, "koi {koi}");
        }
        pond.hold_duckling();
        pond.turns(1);
    }
    let startled = (0..6).filter(|&koi| pond.get_at("koi_hurry", koi) > 0);
    assert!(startled.count() == 6);
}

#[test]
fn the_joystick_steers_and_the_duckling_glides_to_a_stop() {
    for (push, way) in [(0, (0, -1)), (1, (0, 1)), (2, (-1, 0)), (3, (1, 0))] {
        let mut pond = Pond::new();
        pond.put_duckling(180, 185);
        let stick = &mut pond.c64.joystick2;
        stick.up = push == 0;
        stick.down = push == 1;
        stick.left = push == 2;
        stick.right = push == 3;
        let mut before = pond.duckling();
        for _ in 0..40 {
            pond.turns(1);
            let now = pond.duckling();
            assert!((now.0 - before.0).abs() <= 1 && (now.1 - before.1).abs() <= 1);
            before = now;
        }
        let (x, y) = pond.duckling();
        assert_eq!(((x - 180).signum(), (y - 185).signum()), way);
        assert!((x - 180).abs() + (y - 185).abs() > 15);
        pond.c64.joystick2 = Default::default();
        pond.turns(100);
        let stopped = pond.duckling();
        assert_ne!(stopped, (x, y), "it glides on a little");
        pond.turns(20);
        assert_eq!(pond.duckling(), stopped);
    }
}

#[test]
fn w_a_s_and_d_steer_too() {
    for (key, way) in [
        (Key::W, (0, -1)),
        (Key::A, (-1, 0)),
        (Key::S, (0, 1)),
        (Key::D, (1, 0)),
    ] {
        let mut pond = Pond::new();
        pond.put_duckling(180, 185);
        pond.c64.keyboard.press(key);
        pond.turns(30);
        let (x, y) = pond.duckling();
        assert_eq!(((x - 180).signum(), (y - 185).signum()), way, "{key:?}");
    }
}

#[test]
fn a_joystick_in_the_other_port_does_nothing() {
    let mut pond = Pond::new();
    pond.hold_duckling();
    pond.put_duckling(180, 185);
    let stick = &mut pond.c64.joystick1;
    (stick.up, stick.left, stick.fire) = (true, true, true);
    pond.turns(30);
    assert_eq!(pond.duckling(), (180, 185));
}

#[test]
fn the_duckling_stays_in_the_pond() {
    for (up, left) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut pond = Pond::new();
        let stick = &mut pond.c64.joystick2;
        (stick.up, stick.down, stick.left, stick.right) = (up, !up, left, !left);
        for _ in 0..500 {
            pond.turns(1);
            let duckling = pond
                .shown()
                .iter()
                .find(|it| it.number == DUCKLING)
                .unwrap();
            assert!(POND.contains(&(duckling.line + 1)) && POND.contains(&(duckling.line + 21)));
            assert!(
                (32..=311).contains(&duckling.x),
                "all of it shows: {}",
                duckling.x
            );
        }
        let (x, y) = pond.duckling();
        assert!(
            if left { x < 40 } else { x > 300 },
            "it gets to the edge: {x}"
        );
        assert_eq!(y, if up { 138 } else { 229 });
    }
}

#[test]
fn left_alone_it_swims_by_itself_and_a_push_takes_over() {
    let mut pond = Pond::new();
    let start = pond.duckling();
    let mut furthest = 0;
    let mut startled = 0;
    for _ in 0..3000 {
        pond.turns(1);
        furthest = furthest.max((pond.duckling().0 - start.0).abs());
        startled = startled.max(
            (0..KOI)
                .map(|koi| pond.get_at("koi_hurry", koi))
                .max()
                .unwrap(),
        );
    }
    assert!(furthest > 60, "{furthest}");
    assert!(startled > 0, "it meets a koi within a minute");

    pond.put_duckling(180, 185);
    pond.c64.joystick2.left = true;
    pond.turns(20);
    pond.c64.joystick2.left = false;
    pond.turns(200);
    let stopped = pond.duckling();
    pond.turns(400);
    assert_eq!(pond.duckling(), stopped, "it waits for us");
    pond.turns(1500);
    assert_ne!(
        pond.duckling(),
        stopped,
        "until we have been gone for a while"
    );
}

/// It swims over lily pads, but the reeds are nearer to us.
#[test]
fn the_duckling_goes_behind_the_reeds_only() {
    let mut pond = Pond::new();
    for (x, y, behind) in [
        (180, 180, false),
        (180, 229, false),
        (40, 220, true),
        (300, 220, true),
        (40, 145, false),
    ] {
        pond.hold_duckling();
        pond.put_duckling(x, y);
        pond.turns(3);
        let duckling = pond
            .shown()
            .iter()
            .find(|it| it.number == DUCKLING)
            .unwrap();
        assert_eq!(duckling.behind, behind, "at {x}, {y}");
    }
}

// Changes partway down the picture

#[test]
fn the_reflection_ripples_and_nothing_else_does() {
    let mut pond = Pond::new();
    let mut pictures = Vec::new();
    for _ in 0..8 {
        pond.turns(4);
        let mut scrolls = Vec::new();
        pond.run_to_line(20);
        for line in 20..251 {
            // Partway along the line
            pond.c64
                .run_until(200, |c64| (c64.vic.line, c64.vic.cycle) == (line, 30));
            scrolls.push((line, pond.c64.vic.registers[0x16] & 7));
        }
        let (moving, still): (Vec<_>, Vec<_>) = scrolls
            .iter()
            .partition(|(line, _)| REFLECTION.contains(line));
        assert!(still.iter().all(|&(_, scroll)| scroll == 3), "{still:?}");
        let mut kinds: Vec<_> = moving.iter().map(|&(_, scroll)| scroll).collect();
        pictures.push(kinds.clone());
        kinds.sort();
        kinds.dedup();
        assert!(kinds.len() >= 4, "{moving:?}");
        // The next line is never far off, so nothing looks torn.
        assert!(moving
            .windows(2)
            .all(|two| two[0].1.abs_diff(two[1].1) <= 2));
    }
    pictures.dedup();
    assert!(pictures.len() > 4, "it moves");
}

/// A change made while a line is being drawn would show as a step in it.
#[test]
fn the_picture_is_only_changed_where_nobody_can_see_it_happen() {
    let mut pond = Pond::new();
    for _ in 0..200 * 19_656 {
        let before = (pond.c64.vic.registers[0x16], pond.c64.vic.registers[0x21]);
        pond.c64.tick();
        let vic = &pond.c64.vic;
        let is_visible = (17..=54).contains(&vic.cycle) && (51..251).contains(&vic.line);
        if is_visible && before != (vic.registers[0x16], vic.registers[0x21]) {
            // The reflection has nothing in the background color.
            let is_background = before.0 == vic.registers[0x16];
            assert!(
                is_background && REFLECTION.contains(&vic.line),
                "{}, {}",
                vic.line,
                vic.cycle
            );
        }
    }
}

#[test]
fn the_sky_is_dark_and_the_water_is_blue() {
    let mut pond = Pond::new();
    for _ in 0..50 {
        pond.turns(1);
        // Without the border, which is black
        let has = |line, color| pond.line(line)[40..340].contains(&color);
        assert!(has(51, BLACK));
        assert!(has(130, BLUE) && !has(130, BLACK));
        let water = pond.line(142)[40..340].iter();
        assert!(water.filter(|&&color| color == BLUE).count() > 150);
    }
}

/// Everything that isn't meant to move has to keep still.
#[test]
fn the_sky_never_flickers() {
    let mut pond = Pond::new();
    let sky = |pond: &Pond| {
        (51..99)
            .flat_map(|line| pond.line(line).to_vec())
            .collect::<Vec<_>>()
    };
    let first = sky(&pond);
    for turn in 0..500 {
        pond.turns(1);
        assert!(sky(&pond) == first, "turn {turn}");
    }
}

// Being a good guest

/// The most work there can be: the koi in a hurry, all at once, but for one that is
/// near the duckling without touching it, so every row has to be looked at.
#[test]
fn the_busiest_turn_is_within_the_budget() {
    let mut pond = Pond::new();
    let wait = pond.address("wait_for_frame");
    pond.c64.joystick2.right = true;
    pond.c64.joystick2.down = true;
    let mut slowest = 0;
    let mut looks = 0;
    for turn in 0..1000 {
        if turn % 2 == 0 {
            for koi in 0..KOI {
                pond.set_at("koi_hurry", koi, 63);
                pond.set_at("koi_timer", koi, 1);
            }
            // Two on top of each other, so that the chip names them
            let (x, y) = pond.duckling();
            for koi in [10, 11] {
                pond.put_koi(koi, x as u16 + 22, y.max(199) as u8);
                pond.set_at("koi_heading", koi, 6);
            }
            pond.set_at("koi_hurry", 11, 0);
            pond.set("looked_at", 0);
        }
        // From the end of one wait to the start of the next
        pond.c64
            .run_until(20_000, |c64| c64.cpu.next_instruction() == Some(wait));
        pond.run_to_line(BELOW_PICTURE);
        let from = pond.c64.cpu.cycles;
        pond.c64
            .run_until(20_000, |c64| c64.cpu.next_instruction() == Some(wait));
        slowest = slowest.max(pond.c64.cpu.cycles - from);
        looks += u32::from(pond.get("looked_at") == 11 && pond.get_at("koi_hurry", 11) == 0);
        let line = pond.c64.vic.line;
        assert!(!(97..251).contains(&line), "still busy at line {line}");
    }
    println!("{slowest} cycles, {looks} looks");
    assert!(looks > 100, "{looks}");
    assert!(slowest < BUDGET, "{slowest} cycles");
}

#[test]
fn it_never_misses_a_frame_in_ten_minutes() {
    let mut pond = Pond::new();
    let from = pond.c64.cpu.cycles;
    pond.turns(30_000);
    let frames = (pond.c64.cpu.cycles - from) as f64 / 19_656.0;
    assert!((frames - 30_000.0).abs() < 1.0, "{frames}");
}

#[test]
fn it_makes_no_sound_and_needs_nothing_that_is_missing() {
    let mut pond = Pond::new();
    pond.turns(500);
    assert_eq!(pond.c64.unsupported.names().count(), 0);
    // With or without the system's software
    let mut other = Pond::on(open_roms());
    other.turns(500);
    assert_eq!(other.c64.unsupported.names().count(), 0);
    assert!(pond.c64.vic.picture == other.c64.vic.picture);
}

/// When it starts depends on the C64, and must not show.
#[test]
fn it_looks_the_same_whenever_it_starts() {
    let mut pictures = Vec::new();
    for wait in [0, 1, 5, 63, 7_001, 19_655, 123_456] {
        let mut c64 = C64::new(open_roms());
        c64.wait_for_prompt();
        for _ in 0..wait {
            c64.tick();
        }
        let mut pond = Pond::from(c64);
        pond.turns(1500);
        pictures.push(pond.c64.vic.picture.clone());
    }
    assert!(pictures.windows(2).all(|two| two[0] == two[1]));
}

/// Nor may where the beam is as the first turn starts. The interrupts come partway
/// down the picture, so they can be first.
#[test]
fn the_first_pictures_are_right_wherever_the_beam_was() {
    let sky = |pond: &Pond| {
        (59..99)
            .flat_map(|line| pond.line(line).to_vec())
            .collect::<Vec<_>>()
    };
    let expected = sky(&Pond::new());
    for wait in (0..19_656).step_by(2_500) {
        let mut c64 = C64::new(Roms::default());
        for _ in 0..wait {
            c64.tick();
        }
        c64.load_program(KOI_POND.file).unwrap();
        let mut pond = Pond { c64 };
        let turn = pond.address("turn");
        let is_ready = |c64: &C64| c64.cpu.next_instruction() == Some(turn);
        pond.c64.run_until(5_000_000, is_ready);
        for turn in 0..4 {
            pond.turns(1);
            assert!(sky(&pond) == expected, "wait {wait}, turn {turn}");
            for koi in 0..KOI {
                let shape = pond.get_at("koi_shape", koi) / 3;
                assert_eq!(
                    shape,
                    pond.get_at("koi_heading", koi),
                    "koi {koi}, turn {turn}"
                );
            }
        }
    }
}

#[test]
fn it_is_painted_within_three_seconds() {
    let mut c64 = C64::new(Roms::default());
    c64.load_program(KOI_POND.file).unwrap();
    let turn = KOI_POND.address_of("turn");
    let mut cycles = 0;
    while c64.cpu.next_instruction() != turn {
        c64.tick();
        cycles += 1;
        assert!(cycles < 3 * 985_248);
    }
    assert!(KOI_POND.file.len() < 8 * 1024);
}
