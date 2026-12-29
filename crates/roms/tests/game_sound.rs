//! What our own cartridges play: the routine they share in `roms/shared/sound.s`,
//! Deep Roots' tunes and effects, and the noises of Night Train.
//!
//! These look at what each game writes to the sound chip, and when. That says whether
//! a note is the right one. Whether it sounds good needs a person.

use std::collections::BTreeSet;

use emu6502_nes::cartridge::Cartridge;
use emu6502_nes::machine::Machine;
use emu6502_nes::{Buttons, Nes};
use emu6502_roms::{Program, DEEP_ROOTS, NIGHT_TRAIN};

// From sound.inc
const PULSE_1: usize = 0;
const PULSE_2: usize = 1;
const TRIANGLE: usize = 2;
const NOISE: usize = 3;
const VOICES: usize = 4;
const REST: u8 = 0x7F;
const TONE: u8 = 0x80;
const SLIDE: u8 = 0x81;
const GO_TO: u8 = 0x82;
const STOP: u8 = 0x83;
const HISS: u8 = 60;

/// The most cycles the sound routine may take, of the 29,780 in a picture.
const LIMIT: u64 = 1_500;

/// The names used on every cycle, looked up once.
struct Places {
    play_sound: u16,
    play_tune: u16,
    wait_for_picture: u16,
    /// Night Train has none.
    choose_bank: Option<u16>,
}

struct Game {
    nes: Nes,
    program: Program,
    places: Places,
    /// Everything written to the voices, and to the register that switches them on, since
    /// the tune began: in which picture, where and what.
    writes: Vec<(u64, u16, u8)>,
    /// Where the sound routine has read from in a bank that can be switched away, with
    /// the bank that was there.
    read: BTreeSet<(u16, u16)>,
    /// When the sound routine began, and where the stack was, while it runs.
    began: Option<(u64, u8)>,
    /// The longest it has taken, in cycles.
    longest: u64,
    /// Cycles spent waiting for the next picture, in this one.
    waited: u64,
}

impl Game {
    fn title(program: Program) -> Self {
        let at = |name| program.address_of(name).unwrap();
        let mut game = Self {
            nes: Nes::new(Cartridge::from_file(program.file).unwrap()),
            program,
            places: Places {
                play_sound: at("play_sound"),
                play_tune: at("play_tune"),
                wait_for_picture: at("wait_for_picture"),
                choose_bank: program.address_of("choose_bank"),
            },
            writes: Vec::new(),
            read: BTreeSet::new(),
            began: None,
            longest: 0,
            waited: 0,
        };
        game.until("the title", |game| game.get("showing") == 1);
        game
    }

    fn started(program: Program) -> Self {
        let mut game = Self::title(program);
        game.nes.controller1.buttons.start = true;
        game.frames(3);
        game.nes.controller1.buttons.start = false;
        game.until("play", |game| {
            game.get("mode") == 1 && game.get("showing") == 1
        });
        game
    }

    fn at(&self, name: &str) -> u16 {
        self.program
            .address_of(name)
            .unwrap_or_else(|| panic!("nothing is called {name}"))
    }

    fn get(&self, name: &str) -> u8 {
        self.get_one(name, 0)
    }

    fn set(&mut self, name: &str, value: u8) {
        self.set_one(name, 0, value);
    }

    fn get_one(&self, name: &str, index: usize) -> u8 {
        self.nes.peek(self.at(name) + index as u16)
    }

    fn set_one(&mut self, name: &str, index: usize, value: u8) {
        self.nes.poke(self.at(name) + index as u16, value);
    }

    fn tick(&mut self) {
        let done = self.nes.tick();
        if done.is_opcode_fetch && !done.stalled {
            let sp = self.nes.cpu.sp;
            if done.address == self.places.play_sound {
                self.began = Some((done.cycle, sp));
            } else if done.address == self.places.play_tune {
                self.writes.clear();
            } else if Some(done.address) == self.places.choose_bank {
                // The interrupt could come at any moment from here on.
                for voice in 0..VOICES {
                    let high = self.get_one("track_high", voice);
                    assert!(
                        !(0x80..0xC0).contains(&high),
                        "voice {voice} would go on reading from a bank that is going"
                    );
                }
            }
            // It has returned when its return address is off the stack.
            if let Some((cycle, before)) = self.began {
                if sp == before.wrapping_add(2) {
                    self.longest = self.longest.max(done.cycle - cycle);
                    self.began = None;
                }
            }
        }
        let wait = self.places.wait_for_picture;
        if (wait..wait + 7).contains(&self.nes.instruction.0) {
            self.waited += 1;
        }
        if done.is_write && matches!(done.address, 0x4000..=0x400F | 0x4015) {
            assert!(
                self.began.is_some(),
                "only the sound routine may write to the sound chip, not {:04X}",
                self.nes.instruction.0
            );
            let write = (self.nes.ppu.frame, done.address, done.value);
            self.writes.push(write);
        }
        if self.began.is_some() && !done.is_write && (0x8000..0xC000).contains(&done.address) {
            let bank = self.nes.bank_at(done.address).unwrap();
            self.read.insert((bank, done.address));
        }
    }

    fn frame(&mut self) {
        let frame = self.nes.ppu.frame;
        self.waited = 0;
        while self.nes.ppu.frame == frame {
            self.tick();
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

    /// Have an effect begin in the next picture, as `play_effect` does.
    fn start_effect(&mut self, effect: usize) {
        let track = VOICES + self.get_one("effect_voice", effect) as usize;
        let low = self.get_one("effect_low", effect);
        let high = self.get_one("effect_high", effect);
        self.set_one("track_low", track, low);
        self.set_one("track_high", track, high);
        self.set_one("track_left", track, 1);
        self.set_one("track_slide", track, 8);
    }

    /// Every note one voice began: in which picture, and its pitch as written.
    fn notes_of(&self, voice: usize) -> Vec<(u64, u16)> {
        let first = 0x4000 + voice as u16 * 4;
        let mut low = 0;
        let mut notes = Vec::new();
        for &(frame, address, value) in &self.writes {
            if address == first + 2 {
                low = value;
            } else if address == first + 3 {
                notes.push((frame, u16::from_le_bytes([low, value & 7])));
            }
        }
        notes
    }

    /// How many notes one voice began in the last few pictures.
    fn just_played(&self, voice: usize, pictures: u64) -> usize {
        let from = self.nes.ppu.frame - pictures;
        let notes = self.notes_of(voice).into_iter();
        notes.filter(|note| note.0 >= from).count()
    }

    /// Walk into a screen of Deep Roots from beside it, and send its creatures away.
    fn enter(&mut self, screen: u8) {
        let from_right = screen.is_multiple_of(4);
        self.until("the mole standing still", |game| {
            game.get("walked") == 0 && game.get("digging") == 0 && game.get("showing") == 1
        });
        self.set("screen", if from_right { screen + 1 } else { screen - 1 });
        self.set("cell_x", if from_right { 0 } else { 15 });
        self.nes.controller1.buttons.left = from_right;
        self.nes.controller1.buttons.right = !from_right;
        self.until("the dark", |game| game.get("showing") == 0);
        self.nes.controller1.buttons = Buttons::default();
        self.until("the next screen", |game| game.get("showing") == 1);
        assert_eq!(self.get("screen"), screen);
        self.set("creatures", 0);
    }
}

/// A screen in each region of Deep Roots. A region's number is also its bank's.
const REGIONS: [(usize, u8); 4] = [(0, 1), (1, 2), (2, 8), (3, 10)];

fn in_region(screen: u8) -> Game {
    let mut game = Game::started(DEEP_ROOTS);
    // A tune starts when its region is entered, so come from another one.
    game.enter(if screen < 8 { 10 } else { 1 });
    game.enter(screen);
    game
}

/// A note or a rest in a track.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Event {
    /// Pictures since the track began.
    when: u32,
    /// Its number, or `REST`.
    note: u8,
}

/// Follow a track until it comes back to somewhere it has been, or stops. Leaves
/// what it plays, and how many pictures the part that repeats takes.
fn read_track(read: impl Fn(u16) -> u8, start: u16) -> (Vec<Event>, u32) {
    let (mut at, mut when) = (start, 0);
    let mut events = Vec::new();
    let mut been: Vec<(u16, u32)> = Vec::new();
    for _ in 0..1_000 {
        match read(at) {
            TONE => at += 3,
            SLIDE => at += 2,
            STOP => return (events, 0),
            GO_TO => {
                at = u16::from_le_bytes([read(at + 1), read(at + 2)]);
                if let Some(first) = been.iter().find(|it| it.0 >= at) {
                    return (events, when - first.1);
                }
            }
            note => {
                been.push((at, when));
                events.push(Event { when, note });
                when += read(at + 1) as u32;
                at += 2;
            }
        }
    }
    panic!("the track at {start:04X} never ends");
}

/// The four tracks of a region's tune, read from its bank.
fn tune_of(region: usize) -> [(Vec<Event>, u32); VOICES] {
    let cartridge = Cartridge::from_file(DEEP_ROOTS.file).unwrap();
    let read = |at: u16| match at {
        0x8000..=0xBFFF => cartridge.prg_rom[region * 0x4000 + at as usize - 0x8000],
        0xC000.. => cartridge.prg_rom[7 * 0x4000 + at as usize - 0xC000],
        _ => panic!("{at:04X} is not in the cartridge"),
    };
    let tune = DEEP_ROOTS.address_of(&format!("{region}:tune")).unwrap();
    [0, 2, 4, 6].map(|voice| {
        let start = u16::from_le_bytes([read(tune + voice), read(tune + voice + 1)]);
        read_track(read, start)
    })
}

/// Every effect of a game with every one that it can sound together with, starting in
/// the same picture, while each voice of the tune starts a note as well. Play can never
/// ask for more.
fn longest_with_everything_at_once(game: &mut Game) -> u64 {
    let effects = game.at("effect_low") - game.at("effect_voice");
    let mut on_voice = vec![Vec::new(); VOICES];
    for effect in 0..effects as usize {
        on_voice[game.get_one("effect_voice", effect) as usize].push(effect);
    }
    on_voice.retain(|list| !list.is_empty());
    game.longest = 0;
    for combination in 0..on_voice.iter().map(Vec::len).product() {
        for _ in 0..70 {
            let mut rest: usize = combination;
            for list in &on_voice {
                game.start_effect(list[rest % list.len()]);
                rest /= list.len();
            }
            for track in 0..VOICES {
                game.set_one("track_left", track, 1);
            }
            game.frame();
        }
    }
    game.longest
}

#[test]
fn the_sound_routine_is_quick_in_every_region() {
    for (region, screen) in REGIONS {
        let mut game = in_region(screen);
        let in_play = {
            game.longest = 0;
            game.frames(1_000);
            game.longest
        };
        let longest = longest_with_everything_at_once(&mut game);
        println!("region {region}: {longest} cycles at worst, {in_play} for the tune alone");
        assert!(
            (300..=LIMIT).contains(&longest),
            "region {region}: {longest}"
        );
    }
}

#[test]
fn the_sound_routine_is_quick_in_night_train() {
    let mut game = Game::started(NIGHT_TRAIN);
    let longest = longest_with_everything_at_once(&mut game);
    println!("Night Train: {longest} cycles at worst");
    assert!((300..=LIMIT).contains(&longest), "{longest}");
}

/// A turn has to be over before the next picture, or the game slows down.
#[test]
fn turns_still_fit_in_a_picture() {
    for program in [DEEP_ROOTS, NIGHT_TRAIN] {
        let mut game = Game::title(program);
        let (mut least, mut was_showing) = (u64::MAX, false);
        for _ in 0..60 * 60 {
            game.frame();
            let showing = game.get("showing") == 1;
            // Everything is drawn again in the dark, and that takes several.
            if showing && was_showing {
                least = least.min(game.waited);
            }
            was_showing = showing;
        }
        println!("{}: {least} cycles to spare at worst", program.name);
        assert!(least > 1_000, "{}: {least}", program.name);
    }
}

#[test]
fn every_tune_is_in_one_key_and_joins_up() {
    // Which of the twelve notes each region's key has, counted from C
    let keys = [
        ("G", [0, 2, 4, 6, 7, 9, 11]),
        ("D minor", [0, 2, 4, 5, 7, 9, 10]),
        ("E minor", [0, 2, 4, 6, 7, 9, 11]),
        ("D", [1, 2, 4, 6, 7, 9, 11]),
    ];
    for (region, (key, scale)) in keys.into_iter().enumerate() {
        let tune = tune_of(region);
        let loops: Vec<_> = tune.iter().map(|it| it.1).filter(|it| *it > 0).collect();
        let longest = *loops.iter().max().unwrap();
        println!("{key}: {longest} pictures");
        // A voice may go round several times while the others do once.
        assert!(loops.iter().all(|it| longest % it == 0), "{key}: {loops:?}");
        for (voice, (events, _)) in tune.iter().enumerate() {
            for event in events.iter().filter(|event| event.note != REST) {
                if voice == NOISE {
                    assert!(event.note >= HISS, "{key}: {event:?}");
                } else {
                    let in_key = event.note < HISS && scale.contains(&(event.note % 12));
                    assert!(in_key, "{key}: {event:?} on voice {voice}");
                }
            }
        }
    }
}

/// The chip is given the notes that are written down, each in its picture, for two times
/// round.
#[test]
fn each_region_plays_its_own_tune_in_time() {
    for (region, screen) in REGIONS {
        let mut game = in_region(screen);
        let tune = tune_of(region);
        let longest = tune.iter().map(|it| it.1).max().unwrap();
        game.frames(longest as usize * 2 + 60);
        let period = |voice: usize, note: u8| {
            let octave = if voice == TRIANGLE { 12 } else { 0 };
            let at = (note as usize + octave) * 2;
            let low = game.get_one("note_pitch", at);
            u16::from_le_bytes([low, game.get_one("note_pitch", at + 1)])
        };
        // Every bass starts on the first beat.
        let start = game.notes_of(TRIANGLE)[0].0;
        let end = start + longest as u64 * 2;
        for (voice, (events, repeats)) in tune.iter().enumerate() {
            // Whatever comes before the part that repeats is only silence.
            let notes = events.iter().filter(|event| event.note != REST);
            let wanted: BTreeSet<_> = notes
                .flat_map(|event| (0..16).map(move |round| (event, round)))
                .map(|(event, round)| {
                    let when = start + (event.when + round * repeats) as u64;
                    (when, period(voice, event.note))
                })
                .filter(|note| note.0 < end)
                .collect();
            let played = game.notes_of(voice).into_iter();
            let played: BTreeSet<_> = played.filter(|note| note.0 < end).collect();
            assert_eq!(played, wanted, "region {region}, voice {voice}");
        }
    }
}

/// The tune in the bank that goes must not be read from the one that comes.
#[test]
fn a_tune_is_only_read_from_its_own_bank() {
    let mut game = Game::started(DEEP_ROOTS);
    game.read.clear();
    let screens = [2, 10, 8, 1, 8, 2, 1, 10, 1, 2, 8, 10];
    for (turn, screen) in screens.into_iter().enumerate() {
        game.enter(screen);
        // Leave at a different moment each time.
        game.frames(3 + turn * 5);
    }
    for region in 0..4 {
        let names = DEEP_ROOTS.names();
        let tunes = names.filter(|it| it.bank == Some(region) && it.name.starts_with("tune"));
        let ranges: Vec<_> = tunes
            .map(|it| it.address..it.address + it.size.unwrap())
            .collect();
        let reads: Vec<_> = game.read.iter().filter(|it| it.0 == region).collect();
        assert!(reads.len() > 20, "region {region}: {reads:?}");
        for (_, at) in reads {
            let is_tune = ranges.iter().any(|range| range.contains(at));
            assert!(is_tune, "{at:04X} in region {region}");
        }
    }
}

/// Digging borrows the noise from the cellar's tune. The rest of it plays on, and the
/// noise comes back in time.
#[test]
fn an_effect_borrows_a_voice_and_gives_it_back() {
    let mut plain = in_region(8);
    plain.frames(800);
    let mut game = in_region(8);
    let mut borrowed = Vec::new();
    for turn in 0..800 {
        if turn % 47 == 0 {
            game.start_effect(0);
        }
        game.frame();
        if game.get_one("track_high", VOICES + NOISE) > 0 {
            borrowed.push(game.nes.ppu.frame - 1);
        }
    }
    for voice in [PULSE_1, PULSE_2, TRIANGLE] {
        assert_eq!(game.notes_of(voice), plain.notes_of(voice), "voice {voice}");
    }
    let drips = plain.notes_of(NOISE);
    let with_effect = game.notes_of(NOISE);
    let (missing, kept): (Vec<_>, Vec<_>) =
        drips.iter().partition(|note| borrowed.contains(&note.0));
    assert!(
        missing.len() >= 2 && kept.len() >= 3,
        "{missing:?} {kept:?}"
    );
    assert!(kept.iter().all(|note| with_effect.contains(note)), "lost");
    assert!(
        !missing.iter().any(|note| with_effect.contains(note)),
        "broke in"
    );
}

/// A voice that the tune has no use for goes quiet when an effect is over.
#[test]
fn an_effect_leaves_silence_behind() {
    let mut game = in_region(1);
    game.start_effect(0);
    game.frames(3);
    assert_ne!(game.nes.apu.voices[NOISE].volume(), 0);
    game.frames(20);
    let last = game.writes.iter().rfind(|write| write.1 == 0x4015).unwrap();
    assert_eq!(last.2 & 1 << NOISE, 0);
}

/// The mole stands in the garden, with something to its right.
fn beside(what: u8) -> Game {
    let mut game = in_region(1);
    for (name, value) in [("cell_x", 5), ("cell_y", 7), ("walked", 0), ("facing", 0)] {
        game.set(name, value);
    }
    game.set_one("room", 7 * 16 + 6, what);
    game.frame();
    game
}

#[test]
fn digging_is_three_scrapes() {
    let mut game = beside(3);
    game.nes.controller1.buttons.a = true;
    game.frames(3);
    game.nes.controller1.buttons.a = false;
    game.until("the digging", |game| game.get("digging") == 0);
    game.frames(3);
    assert_eq!(game.just_played(NOISE, 30), 3);
}

#[test]
fn a_wall_is_knocked_on_once() {
    let mut game = beside(2);
    game.nes.controller1.buttons.right = true;
    game.frames(60);
    assert_eq!(game.just_played(NOISE, 60), 1, "however long it is held");
    game.nes.controller1.buttons.right = false;
    game.frames(5);
    game.nes.controller1.buttons.right = true;
    game.frames(5);
    assert_eq!(game.just_played(NOISE, 10), 1);
}

#[test]
fn turning_to_another_wall_knocks_on_that_one_too() {
    let mut game = beside(2);
    game.set_one("room", 8 * 16 + 5, 2); // And one below
    game.nes.controller1.buttons.right = true;
    game.frames(30);
    assert_eq!(game.just_played(NOISE, 30), 1);
    // Straight from one to the other, without letting go in between
    game.nes.controller1.buttons.right = false;
    game.nes.controller1.buttons.down = true;
    game.frames(30);
    assert_eq!(game.just_played(NOISE, 30), 1);
    game.frames(30);
    assert_eq!(game.just_played(NOISE, 30), 0, "and only once");
}

#[test]
fn a_seed_is_three_notes_going_up() {
    let mut game = beside(5);
    game.nes.controller1.buttons.right = true;
    game.until("the seed", |game| game.get("found") > 0);
    game.nes.controller1.buttons.right = false;
    game.frames(35);
    // On the voice that was playing the tune's answers
    let notes = game.notes_of(PULSE_2);
    let rising = notes.windows(3).filter(|it| {
        let quick = it[1].0 == it[0].0 + 4 && it[2].0 == it[1].0 + 4;
        quick && it[0].1 > it[1].1 && it[1].1 > it[2].1
    });
    assert_eq!(rising.count(), 1, "{notes:?}");
}

#[test]
fn a_creature_is_a_thump_and_a_falling_note() {
    let mut game = beside(0);
    let (x, y) = (game.get("mole_x"), game.get("mole_y"));
    game.set("creature_x", x);
    game.set("creature_y", y);
    game.set("creatures", 1);
    game.until("a bump", |game| game.get("bumped") > 0);
    game.set("creatures", 0);
    game.frames(4);
    assert_eq!(game.just_played(NOISE, 6), 1);
    let before = game.nes.apu.voices[PULSE_2].period();
    game.frames(10);
    let after = game.nes.apu.voices[PULSE_2].period();
    assert!(after > before + 100, "{before} {after}");
    // The next note of the tune stays where it is again.
    game.frames(80);
    let slide = game.writes.iter().rfind(|write| write.1 == 0x4005);
    assert_eq!(slide.unwrap().2, 8);
}

#[test]
fn the_engine_beats_faster_with_the_train() {
    let mut game = Game::started(NIGHT_TRAIN);
    game.nes.controller1.buttons.a = true;
    game.until("leaving", |game| game.get("doors") == 0);
    game.until("some speed", |game| game.get("speed") == 1);
    game.writes.clear();
    game.until("full speed", |game| game.get("speed") == 4);
    game.frames(60);
    let beats = game.notes_of(NOISE);
    let gaps: Vec<_> = beats.windows(2).map(|it| it[1].0 - it[0].0).collect();
    println!("{gaps:?}");
    assert!(gaps[0] >= 20, "{gaps:?}");
    assert_eq!(gaps[gaps.len() - 3..], [8, 8, 8]);
    // A beat waits for the next picture, so a gap can be one too long.
    assert!(gaps.windows(2).all(|it| it[1] <= it[0] + 1), "{gaps:?}");

    // They stop when it does.
    game.set("next_stop", 5);
    game.nes.controller1.buttons = Buttons::default();
    game.nes.controller1.buttons.b = true;
    game.until("a stop", |game| {
        game.get("speed") == 0 && game.get("speed_part") == 0
    });
    game.frames(3);
    game.writes.clear();
    game.frames(120);
    assert_eq!(game.notes_of(NOISE), []);
}

#[test]
fn the_brakes_squeal_until_they_are_let_go_or_the_train_stops() {
    let mut game = Game::started(NIGHT_TRAIN);
    game.nes.controller1.buttons.a = true;
    game.until("leaving", |game| game.get("doors") == 0);
    game.nes.controller1.buttons = Buttons::default();
    let squeals = |game: &Game| game.get("voices_on") & 1 << PULSE_2 != 0;
    for let_go in [true, false] {
        game.set("next_stop", 5);
        game.set("speed", 2);
        game.frames(3);
        assert!(!squeals(&game), "it rolls quietly");
        game.nes.controller1.buttons.b = true;
        game.frames(3);
        assert!(squeals(&game));
        if let_go {
            game.nes.controller1.buttons.b = false;
        } else {
            game.until("a stop", |game| {
                game.get("speed") == 0 && game.get("speed_part") == 0
            });
        }
        game.frames(3);
        assert!(!squeals(&game));
    }
}

#[test]
fn every_station_has_its_doors_and_chime() {
    let mut game = Game::title(NIGHT_TRAIN);
    // It drives itself. The first station is where it starts.
    for stop in 1..=3 {
        game.until("leaving", |game| game.get("doors") == 0);
        assert_eq!(game.get("next_stop"), stop);
        game.frames(2);
        let shut = game.notes_of(NOISE).last().unwrap().1;
        assert_eq!(shut, 3, "air, as the doors close");
        game.writes.clear();
        game.until("the doors", |game| game.get("doors") == 1);
        assert_eq!(game.notes_of(PULSE_1), [], "no chime on the way");
        game.frames(40);
        let chime = game.notes_of(PULSE_1);
        assert_eq!(chime.len(), 3);
        // A5, D5 and E5, in waves a second
        for (note, hertz) in chime.iter().zip([880.0, 587.3, 659.3]) {
            let plays = 1_789_773.0 / 16.0 / (note.1 as f64 + 1.0);
            assert!(
                (plays / hertz - 1.0f64).abs() < 0.01,
                "{plays}, not {hertz}"
            );
        }
    }
}
