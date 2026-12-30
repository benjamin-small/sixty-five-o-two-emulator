//! What our own C64 programs play: the routine they share in `roms/shared/sid.s`, the
//! effects of Turnip Patrol and Pellet Eater, and Koi Pond's tune.
//!
//! These look at what each program tells the sound chip, and at what the chip then plays.
//! Whether it sounds good needs a person.

use emu6502_c64::{Machine, Roms, C64};
use emu6502_roms::{Program, KOI_POND, PELLET_EATER, TURNIP_PATROL};

// From sid.inc
const VOICES: usize = 3;
const LIKE: u8 = 0x80;
const SLIDE: u8 = 0x81;
const GO_TO: u8 = 0x82;

const PROGRAMS: [Program; 3] = [TURNIP_PATROL, PELLET_EATER, KOI_POND];
/// The two games, and how many effects each has.
const GAMES: [(Program, u8); 2] = [(TURNIP_PATROL, 14), (PELLET_EATER, 13)];

/// The most cycles the sound routine may take, of the 19,656 in a turn.
const LIMIT: u64 = 400;

#[derive(Clone)]
struct Game {
    c64: C64,
    program: Program,
    /// The longest the sound routine has taken.
    longest: u64,
    /// The turn, voice and pitch of each note that started.
    started: Vec<(u32, usize, u16)>,
    turn: u32,
}

impl Game {
    fn new(program: Program) -> Self {
        let mut c64 = C64::new(Roms::default());
        c64.load_program(program.file).unwrap();
        let mut game = Self {
            c64,
            program,
            longest: 0,
            started: Vec::new(),
            turn: 0,
        };
        let turn = game.at("turn");
        game.c64
            .run_until(10_000_000, |c64| c64.cpu.next_instruction() == Some(turn));
        game
    }

    /// A game that is over, and stays so. Nothing happens in it, so nothing is heard
    /// that a test didn't ask for.
    fn over(program: Program) -> Self {
        let mut game = Self::new(program);
        game.turns(30);
        let over = if program.id == "turnip-patrol" { 4 } else { 3 };
        game.set("mode", over);
        game.quiet_turns(200);
        assert_eq!(game.get("mode"), over);
        game.started.clear();
        game
    }

    fn at(&self, name: &str) -> u16 {
        self.program
            .address_of(name)
            .unwrap_or_else(|| panic!("nothing in {} is called {name}", self.program.id))
    }

    fn get(&self, name: &str) -> u8 {
        self.get_one(name, 0)
    }

    fn get_one(&self, name: &str, index: usize) -> u8 {
        self.c64.peek(self.at(name) + index as u16)
    }

    fn set(&mut self, name: &str, value: u8) {
        self.set_one(name, 0, value);
    }

    fn set_one(&mut self, name: &str, index: usize, value: u8) {
        self.c64.poke(self.at(name) + index as u16, value);
    }

    /// Play turns, watching what the sound routine does.
    fn turns(&mut self, count: u32) {
        let (turn, play_sound) = (self.at("turn"), self.at("play_sound"));
        for _ in 0..count {
            self.c64.run_until(200_000, |c64| {
                c64.cpu.next_instruction() == Some(play_sound)
            });
            let (from, sp) = (self.c64.cpu.cycles, self.c64.cpu.sp);
            let written = |c64: &C64| c64.sid.writes.back().map(|write| write.cycle);
            let before = written(&self.c64);
            self.c64
                .run_until(5_000, |c64| c64.cpu.sp == sp.wrapping_add(2));
            self.longest = self.longest.max(self.c64.cpu.cycles - from);

            // A note starts when its voice is held after being let go.
            let new: Vec<_> = self
                .c64
                .sid
                .writes
                .iter()
                .filter(|write| before.is_none_or(|before| write.cycle > before))
                .copied()
                .collect();
            let starts: Vec<_> = new
                .iter()
                .filter(|write| {
                    write.address < 0xD415
                        && (write.address - 0xD400) % 7 == 4
                        && write.value & 1 == 1
                })
                .map(|write| (write.address - 0xD400) as usize / 7)
                .collect();
            assert!(starts.len() <= 1, "two notes started in a turn");
            for voice in starts {
                self.started.push((self.turn, voice, self.pitch(voice)));
            }
            let from = self.c64.cpu.cycles;
            self.c64
                .run_until(200_000, |c64| c64.cpu.next_instruction() == Some(turn));
            let strays = self.c64.sid.writes.iter().filter(|write| {
                write.cycle > from && write.address < 0xD415 && write.instruction.is_some()
            });
            assert_eq!(strays.count(), 0, "only play_sound writes to the voices");
            self.turn += 1;
        }
    }

    /// Play turns of a game that is over, without letting the next begin.
    fn quiet_turns(&mut self, count: u32) {
        for _ in 0..count {
            self.set("pause", 100);
            self.turns(1);
        }
    }

    fn pitch(&self, voice: usize) -> u16 {
        let registers = &self.c64.sid.registers[voice * 7..];
        u16::from_le_bytes([registers[0], registers[1]])
    }

    /// Call `play_effect`, between two turns.
    fn play(&mut self, effect: u8) {
        let back = self.c64.cpu.next_instruction().unwrap();
        let sp = self.c64.cpu.sp;
        for byte in back.wrapping_sub(1).to_be_bytes() {
            self.c64.ram[0x100 + self.c64.cpu.sp as usize] = byte;
            self.c64.cpu.sp = self.c64.cpu.sp.wrapping_sub(1);
        }
        let kept = (self.c64.cpu.x, self.c64.cpu.y);
        self.c64.cpu.a = effect;
        self.c64
            .cpu
            .jump_to(self.program.address_of("play_effect").unwrap());
        self.c64.run_until(500, |c64| {
            c64.cpu.sp == sp && c64.cpu.next_instruction() == Some(back)
        });
        assert_eq!(self.c64.cpu.next_instruction(), Some(back));
        // Whatever called it may still need these.
        assert_eq!((self.c64.cpu.x, self.c64.cpu.y), kept);
    }

    /// The notes in a track, up to its end or where it goes round, with how many turns each lasts.
    fn track(&self, start: u16) -> Vec<(u8, u8)> {
        let (mut at, mut notes) = (start, Vec::new());
        loop {
            let [what, value] = [self.c64.peek(at), self.c64.peek(at + 1)];
            match what {
                LIKE | SLIDE => {}
                GO_TO.. => return notes,
                _ => notes.push((what, value)),
            }
            at += 2;
        }
    }

    fn effect(&self, effect: u8) -> (usize, Vec<(u8, u8)>) {
        let one = |name| self.get_one(name, effect as usize);
        let start = u16::from_le_bytes([one("effect_low"), one("effect_high")]);
        (one("effect_voice") as usize, self.track(start))
    }

    /// What the chip has to be told for a note.
    fn pitch_of(&self, note: u8) -> u16 {
        let bytes = [0, 1].map(|byte| self.get_one("note_pitch", note as usize * 2 + byte));
        u16::from_le_bytes(bytes)
    }
}

#[test]
fn every_note_has_its_pitch() {
    for program in PROGRAMS {
        let game = Game::new(program);
        for note in 0..72 {
            // Note 0 is the C that is 45 notes below the A of 440 waves a second.
            let hertz = 440.0 * 2f64.powf((note as f64 - 45.0) / 12.0);
            let expected = (hertz * 16_777_216.0 / 985_248.0).round();
            assert_eq!(
                game.pitch_of(note) as f64,
                expected,
                "{}: {note}",
                program.id
            );
        }
    }
}

#[test]
fn it_takes_at_most_400_cycles_whatever_plays() {
    for program in PROGRAMS {
        let mut game = Game::new(program);
        game.turns(3000);
        assert!(game.longest <= LIMIT, "{}: {}", program.id, game.longest);
        assert!(game.started.len() > 30, "{}", program.id);
    }
    // Any three at once, all of them due in the same turn
    for (program, effects) in GAMES {
        let mut game = Game::over(program);
        let on = |voice| (0..effects).filter(move |&it| voice == usize::from(it % 3));
        for (first, second) in on(0).flat_map(|first| on(1).map(move |second| (first, second))) {
            for third in on(2) {
                for effect in [first, second, third] {
                    game.play(effect);
                }
                game.quiet_turns(12);
                for track in 0..VOICES {
                    game.set_one("track_effect", track, 0);
                }
            }
        }
        assert!(game.longest <= LIMIT, "{}: {}", program.id, game.longest);
    }
}

#[test]
fn every_effect_is_heard_at_once_plays_its_notes_and_ends() {
    for (program, effects) in GAMES {
        let quiet = Game::over(program);
        for effect in 0..effects {
            let mut game = quiet.clone();
            let (voice, notes) = game.effect(effect);
            assert!(!notes.is_empty() && voice < VOICES);
            let what = format!("{}: effect {effect}", program.id);
            // Wherever the chip's timer is, which goes round every 9 cycles while the
            // voice is silent
            for timer in 0..9 {
                let mut game = quiet.clone();
                game.c64.sid.voices[voice].envelope.timer = timer;
                game.play(effect);
                game.quiet_turns(1);
                let level = game.c64.sid.voices[voice].envelope.level;
                assert!(level > 20, "{what} is at level {level}, from {timer}");
            }
            game.play(effect);
            game.quiet_turns(2);
            assert_eq!(game.started.len(), 1, "{what}");

            let length: u32 = notes.iter().map(|&(_, turns)| turns as u32).sum();
            game.quiet_turns(length);
            let pitches: Vec<_> = game.started.iter().map(|&(.., pitch)| pitch).collect();
            let expected: Vec<_> = notes.iter().map(|&(note, _)| game.pitch_of(note)).collect();
            assert_eq!(pitches, expected, "{what}");
            // It has let go of its voice, and leaves it silent.
            assert_eq!(game.get_one("track_high", voice), 0, "{what}");
            game.quiet_turns(2);
            assert_eq!(game.c64.sid.voices[voice].envelope.level, 0, "{what}");
        }
    }
}

/// A slide that goes below 0 comes out at the top, as a sudden high note.
#[test]
fn no_slide_goes_past_the_end_of_the_range() {
    for (program, effects) in GAMES {
        let quiet = Game::over(program);
        for effect in 0..effects {
            let mut game = quiet.clone();
            let (voice, notes) = game.effect(effect);
            game.play(effect);
            game.quiet_turns(1);
            let mut last = (game.started.len(), game.pitch(voice));
            for turn in 0..notes.iter().map(|&(_, turns)| turns as u32).sum() {
                game.quiet_turns(1);
                let now = (game.started.len(), game.pitch(voice));
                let what = format!("{}: effect {effect}, turn {turn}", program.id);
                // No effect slides by more than 6 in the high byte.
                let is_new = now.0 != last.0;
                assert!(
                    is_new || now.1.abs_diff(last.1) <= 6 << 8,
                    "{what}: {last:?} {now:?}"
                );
                last = now;
            }
        }
    }
}

#[test]
fn the_more_important_of_two_effects_has_the_voice() {
    for (program, effects) in GAMES {
        let quiet = Game::over(program);
        let voice = |effect| quiet.effect(effect).0;
        for (one, other) in (0..effects).flat_map(|one| (0..effects).map(move |it| (one, it))) {
            if voice(one) != voice(other) || one == other {
                continue;
            }
            let mut game = quiet.clone();
            game.play(one);
            game.quiet_turns(2);
            game.play(other);
            game.quiet_turns(1);
            let playing = game.get_one("track_effect", voice(one));
            assert_eq!(playing, one.max(other), "{}", program.id);
        }
        // Once the most important is over, the least can have its voice.
        for (last, first) in (1..effects).map(|it| (it, 0)) {
            if voice(last) != voice(first) {
                continue;
            }
            let mut game = quiet.clone();
            game.play(last);
            game.quiet_turns(100);
            game.play(first);
            game.quiet_turns(1);
            assert_eq!(game.started.last().unwrap().0, game.turn - 1);
            assert_eq!(game.get_one("track_effect", voice(first)), first);
        }
    }
}

/// A real game of Turnip Patrol, with a fleet that keeps still.
fn patrol() -> Game {
    let mut game = Game::new(TURNIP_PATROL);
    game.turns(30);
    game.c64.joystick2.fire = true;
    game.turns(3);
    game.c64.joystick2.fire = false;
    assert_eq!(game.get("demo"), 0);
    while game.get("mode") != 0 {
        game.turns(1);
    }
    game.set("fleet_speed", 0);
    game.set("next_raid", 255);
    game.set("next_slime", 255);
    game.started.clear();
    game
}

#[test]
fn turnip_patrols_beat_quickens_as_aliens_go() {
    let mut last = u32::MAX;
    for aliens in [32, 20, 8, 1] {
        let mut game = patrol();
        game.set("aliens", aliens);
        game.set("next_beat", 1);
        game.turns(150);
        let beats: Vec<_> = game.started.iter().filter(|start| start.1 == 2).collect();
        let waits: Vec<_> = beats.windows(2).map(|two| two[1].0 - two[0].0).collect();
        assert!(waits.windows(2).all(|two| two[0] == two[1]), "{waits:?}");
        assert!(waits[0] < last, "{aliens} aliens: {waits:?}");
        last = waits[0];
        // It goes round four notes, and no two in a row are the same.
        assert!(beats.windows(2).all(|two| two[0].2 != two[1].2));
    }
    assert!(last <= 12, "the last alien is {last} turns a beat");
}

#[test]
fn turnip_patrol_is_silent_when_there_is_nobody_to_shoot() {
    let mut game = patrol();
    game.set("aliens", 0);
    game.set_one("raider_state", 0, 4);
    game.turns(3);
    game.started.clear();
    game.set("mode", 4);
    game.quiet_turns(100);
    assert_eq!(game.started, []);
}

#[test]
fn a_shot_is_heard() {
    let mut game = patrol();
    game.c64.joystick2.fire = true;
    game.turns(3);
    let shots: Vec<_> = game.started.iter().filter(|start| start.1 == 0).collect();
    assert_eq!(shots.len(), 1);
}

/// The scale goes up as the hamster's cheeks fill.
#[test]
fn pellet_eaters_pellets_go_up_a_scale() {
    let mut game = Game::new(PELLET_EATER);
    let mut last = (0, 0);
    let mut heard = 0;
    for _ in 0..3000 {
        game.started.clear();
        let before = game.get("cheeks");
        game.turns(1);
        // Picked up in this turn, so heard at the start of the next. It can wait for up
        // to two notes of other effects, as only one starts in each turn.
        if game.get("cheeks") == before + 1 {
            game.turns(3);
            let note = game.started.iter().find(|start| start.1 == 0);
            let pitch = note.expect("a pellet makes a sound").2;
            assert!(before == 0 || last.0 != before - 1 || pitch > last.1);
            last = (before, pitch);
            heard += 1;
        }
    }
    assert!(heard > 20, "{heard}");
}

// Koi Pond

#[test]
fn the_ponds_tune_stays_together() {
    let pond = Game::new(KOI_POND);
    let lengths = [0, 1, 2].map(|voice| {
        let one = |name| pond.get_one(name, voice);
        let start = u16::from_le_bytes([one("tune_low"), one("tune_high")]);
        let notes = pond.track(start);
        notes.iter().map(|&(_, turns)| turns as u32).sum::<u32>()
    });
    assert!(lengths[0] > 20 * 50, "at least 20 seconds: {lengths:?}");
    assert!(
        lengths.iter().all(|&length| length == lengths[0]),
        "{lengths:?}"
    );

    // It goes round, note for note, without losing a turn.
    let mut pond = Game::new(KOI_POND);
    pond.turns(2 * lengths[0]);
    // The third voice has drips in it.
    for voice in 0..2 {
        let notes = |number: u32| -> Vec<_> {
            let from = number * lengths[0];
            let of_voice = pond.started.iter().filter(|start| start.1 == voice);
            let of_round = of_voice.filter(|start| (from..from + lengths[0]).contains(&start.0));
            of_round
                .map(|&(turn, _, pitch)| (turn - from, pitch))
                .collect()
        };
        let (first, second) = (notes(0), notes(1));
        assert!(first.len() >= 8 && first.len() == second.len());
        for (one, other) in first.iter().zip(&second) {
            assert_eq!(one.1, other.1);
            // A note can wait for two others, as only one starts in each turn. It
            // makes up for that with its next one.
            assert!(one.0.abs_diff(other.0) <= 2, "{one:?} {other:?}");
        }
    }
}

#[test]
fn a_drip_borrows_a_voice_and_the_tune_goes_on() {
    let mut calm = Game::new(KOI_POND);
    let mut pond = Game::new(KOI_POND);
    calm.turns(600);
    pond.turns(100);
    pond.started.clear();
    calm.started.retain(|start| start.0 >= 100);
    pond.c64.joystick2.right = true;
    pond.turns(20);
    pond.c64.joystick2.right = false;
    let drips = pond.started.iter().filter(|start| start.1 == 2).count();
    assert!(drips >= 1, "{:?}", pond.started);
    pond.turns(480);
    // Until the other duckling, left alone for so long, sets off by itself
    let after = |game: &Game| -> Vec<_> {
        game.started
            .iter()
            .filter(|start| (200..400).contains(&start.0))
            .copied()
            .collect()
    };
    assert!(after(&pond).len() > 5);
    assert_eq!(after(&pond), after(&calm));
}

#[test]
fn the_low_voice_gets_slowly_brighter_and_darker() {
    let mut pond = Game::new(KOI_POND);
    let mut edges = Vec::new();
    for _ in 0..1500 {
        pond.turns(1);
        edges.push(pond.c64.sid.filter_edge());
    }
    let (low, high) = (
        edges[10..].iter().min().unwrap(),
        edges.iter().max().unwrap(),
    );
    assert!(high > &(low * 3), "{low} to {high}");
    // Never by more than a twentieth at once, so nobody hears steps
    for two in edges[10..].windows(2) {
        assert!(
            two[0].abs_diff(two[1]) * 20 <= two[0].max(two[1]),
            "{two:?}"
        );
    }
    assert_eq!(
        pond.c64.sid.registers[0x17] & 7,
        1,
        "only the first voice is filtered"
    );
}
