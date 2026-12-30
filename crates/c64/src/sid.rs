//! The sound chip, the MOS 6581, which everyone calls the SID.
//!
//! It has three voices. Each is a counter that goes round once for every wave, and a
//! shape that is read off that counter: triangle, sawtooth, pulse or noise. A bigger number
//! for the pitch moves the counter in bigger steps, so it gives a higher note.
//!
//! A second set of counters makes each note rise when it starts, and fade when it ends.
//! See [`Envelope`]. A program can read the third voice's wave and envelope, and
//! some use its noise as dice.
//!
//! The voices are then mixed, some of them through a filter that takes away high or low notes.
//! What comes out is collected in [`C64::sound`](crate::C64::sound).

use alloc::collections::VecDeque;

use emu6502_machine::{ChipFilter, Levels, RegisterWrite, SoundVoice, MOST_VOICES};

use crate::CYCLES_PER_SECOND;

/// The voices, in the order of [`Sid::levels`].
pub const VOICES: [SoundVoice; 3] = [voice("Voice 1"), voice("Voice 2"), voice("Voice 3")];

const fn voice(name: &'static str) -> SoundVoice {
    SoundVoice { name, highest: 255 }
}

/// The bits of a voice's fifth register, which picks its waves and starts its notes.
mod control {
    /// Start a note when this goes from 0 to 1, and let go of it when it goes back. (Known as
    /// the gate)
    pub const NOTE: u8 = 0x01;
    /// Start the wave over whenever the voice before does. (Known as hard sync)
    pub const SYNC: u8 = 0x02;
    /// Turn the triangle upside down for half of each wave of the voice before. (Known as
    /// ring modulation)
    pub const RING: u8 = 0x04;
    /// Hold the wave at its start. Made for testing the chip, and used by music.
    pub const TEST: u8 = 0x08;
    pub const TRIANGLE: u8 = 0x10;
    pub const SAWTOOTH: u8 = 0x20;
    pub const PULSE: u8 = 0x40;
    pub const NOISE: u8 = 0x80;
}

/// How many cycles each of the 256 steps of a rise takes, by the number programs give.
/// Fading takes as long, until it slows down.
const PERIODS: [u16; 16] = [
    9, 32, 63, 95, 149, 220, 267, 313, 392, 977, 1954, 3126, 3907, 11720, 19532, 31251,
];

/// How many values the timer behind those has. The chip shuffles 15 bits instead of counting,
/// which never gives all zeros, so it is one less than you would expect.
const TIMER_VALUES: u16 = 0x7FFF;

/// The highest bit of [`Voice::phase`].
const TOP: u32 = 0x80_0000;
/// All of its bits.
const PHASE: u32 = 0xFF_FFFF;
/// The bit of it that moves the noise along when it goes from 0 to 1.
const MOVES_NOISE: u32 = 0x08_0000;
/// All the bits behind the noise.
const NOISE: u32 = 0x7F_FFFF;
/// Which of those the noise is made of, highest first.
const NOISE_TAPS: [u32; 8] = [20, 18, 14, 11, 9, 5, 2, 0];
/// The same, as bits.
const TAPPED: u32 = 0x14_4A25;
/// The three of them that a weak pull still reaches.
const WEAKLY_PULLED: u32 = 0x25;

/// How long the bits behind the noise need to fill up with ones while a voice is held at its
/// start, in cycles. In a real chip this varies, and takes longer while it is cold. In
/// the recordings they last for more than two pictures.
const NOISE_FILLS: u32 = 100_000;
/// How long a voice's last level stays once no wave is chosen, in cycles. This varies too.
const WAVE_STAYS: u32 = 50_000;
/// How long the chip's wires remember a value, in cycles. So does this.
const BUS_STAYS: u16 = 0x1D00;

/// Whether a note is rising or fading.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stage {
    /// It gets louder, up to 255.
    Attack,
    /// It fades to the level it holds at, and stays there.
    Decay,
    /// The program let go of it, so it fades to nothing.
    #[default]
    Release,
}

/// Makes a note rise and fade. (Known as an ADSR envelope, for its four parts: attack,
/// decay, sustain and release)
///
/// A timer counts up to a number from a table. Each time it gets there, the level goes up
/// or down by one. On the way down the steps get slower, which sounds more natural.
///
/// The timer only looks for one exact number. If a program picks a shorter time just after
/// the timer has passed it, the timer has to go all the way round, which is 32,767 cycles.
/// The note starts late, and musicians had to work around that. (Known as the ADSR
/// delay bug)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    /// How loud the note is, from 0 to 255.
    pub level: u8,
    /// What programs read for that, which is one cycle old.
    pub shown: u8,
    /// Whether it is rising or fading.
    pub stage: Stage,
    /// Which of the program's three rates the timer uses. It changes a cycle or two before
    /// `stage` does.
    pub rate: Stage,
    /// Counts cycles until the next step, and starts over at 32,767.
    pub timer: u16,
    /// How many times the timer must run out for one step down: 1, 2, 4, 8, 16 or 30.
    ///
    /// It only changes when the level lands on 255, 93, 54, 26, 14, 6 or 0. So a note that is
    /// let go of while it rises fades at a different speed from one that got to the top.
    pub slowed_by: u8,
    /// How many of those have gone by.
    pub slowed: u8,
    /// It has faded to 0, and stays there until the next note.
    pub ended: bool,
    /// Whether a program is holding the note.
    pub held: bool,
    /// How many cycles ago it started holding it, or let go. It stops counting at 3.
    pub held_for: u8,
    /// How many cycles until the chip acts on the timer having run out. 0 if it hasn't.
    pub acts_in: u8,
    /// How many cycles until the level changes. 0 if it isn't about to.
    pub steps_in: u8,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            level: 0,
            shown: 0,
            stage: Stage::Release,
            rate: Stage::Release,
            timer: 0,
            slowed_by: 1,
            slowed: 0,
            ended: true,
            held: false,
            held_for: 3,
            acts_in: 0,
            steps_in: 0,
        }
    }
}

impl Envelope {
    /// Hold a note, or let go of it.
    fn hold(&mut self, held: bool) {
        if held != self.held {
            self.held = held;
            self.held_for = 0;
        }
    }

    /// Run one cycle. `rates` are the voice's last two registers: how fast to rise and fall,
    /// then the level to hold and how fast to let go.
    fn tick(&mut self, rates: [u8; 2]) {
        self.shown = self.level;
        self.change_stage();

        let rate = match self.rate {
            Stage::Attack => rates[0] >> 4,
            Stage::Decay => rates[0] & 0x0F,
            Stage::Release => rates[1] & 0x0F,
        };
        self.timer = self.timer.wrapping_add(1) % TIMER_VALUES;
        if self.timer == PERIODS[rate as usize] {
            self.timer = 0;
            self.acts_in = 3;
        }
        if runs_out(&mut self.acts_in) {
            self.act();
        }
        if runs_out(&mut self.steps_in) && !self.ended {
            self.step(rates[1] >> 4);
        }
    }

    /// The chip takes three cycles to get round to a note that starts, or is let go of. On the
    /// first of a new note it uses the wrong rate, which can set off the delay above.
    fn change_stage(&mut self) {
        match (self.held, self.held_for) {
            (true, 0) => self.rate = Stage::Decay,
            (true, 1) => self.rate = Stage::Attack,
            (true, 2) => {
                self.stage = Stage::Attack;
                self.ended = false;
            }
            (false, 1) => self.rate = Stage::Release,
            (false, 2) => self.stage = Stage::Release,
            _ => {}
        }
        self.held_for = self.held_for.saturating_add(1).min(3);
    }

    /// The timer ran out two cycles ago. Take a step, unless fading has slowed down.
    fn act(&mut self) {
        if self.stage == Stage::Attack {
            self.slowed = 0;
            self.steps_in = 2;
            return;
        }
        self.slowed = self.slowed.saturating_add(1);
        if self.slowed >= self.slowed_by {
            self.slowed = 0;
            // Counting takes a cycle more than not having to.
            self.steps_in = if self.slowed_by > 1 { 3 } else { 2 };
        }
    }

    fn step(&mut self, holds_at: u8) {
        match self.stage {
            Stage::Attack => {
                self.level = self.level.wrapping_add(1);
                if self.level == 255 {
                    self.stage = Stage::Decay;
                    self.rate = Stage::Decay;
                }
            }
            // 15 is 255, and 1 is 17.
            Stage::Decay if self.level == holds_at * 17 => return,
            _ => self.level = self.level.wrapping_sub(1),
        }
        self.slowed_by = match self.level {
            255 | 0 => 1,
            93 => 2,
            54 => 4,
            26 => 8,
            14 => 16,
            6 => 30,
            _ => self.slowed_by,
        };
        self.ended = self.level == 0;
    }
}

/// Count down, and say whether it just got to 0.
fn runs_out(left: &mut u8) -> bool {
    let was_running = *left > 0;
    *left = left.saturating_sub(1);
    was_running && *left == 0
}

/// One of the three voices. Its registers are in [`Sid::registers`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voice {
    /// How far through its wave it is, in 24 bits. The pitch is added to it on every cycle.
    pub phase: u32,
    /// Whether its pulse is high. It follows the phase a cycle late.
    pub pulse_is_high: bool,
    /// How high its wave is, from 0 to 4,095. The middle is silence.
    pub wave: u16,
    /// How many cycles that stays for once no wave is chosen.
    pub wave_stays: u32,
    /// The 23 bits behind the noise. Each step moves them along and makes a new one out of
    /// two of them. (Known as its shift register)
    pub noise: u32,
    /// The noise takes three cycles to move along by one, and this counts them down. The bits
    /// move when it gets to 1. It is 0 while they stand still.
    pub noise_moving: u8,
    /// How many cycles it has been held at its start. After a while this fills `noise` with ones.
    pub held_at_start: u32,
    /// How its note rises and fades.
    pub envelope: Envelope,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            // What real chips start with
            phase: 0x55_5555,
            pulse_is_high: false,
            wave: 0,
            wave_stays: 0,
            noise: NOISE - 1,
            noise_moving: 0,
            held_at_start: 0,
            envelope: Envelope::default(),
        }
    }
}

impl Voice {
    /// How far its wave is from the middle, times how loud the note is.
    fn output(&self) -> i32 {
        (self.wave as i32 - 0x800) * self.envelope.level as i32
    }

    /// Move along its wave. Returns whether the top bit went from 0 to 1, which can start
    /// another voice's wave over.
    fn step(&mut self, registers: &[u8]) -> bool {
        if registers[4] & control::TEST != 0 {
            self.phase = 0;
            self.noise_moving = 0;
            self.held_at_start = self.held_at_start.saturating_add(1);
            if self.held_at_start == NOISE_FILLS {
                self.noise = NOISE;
            }
            return false;
        }
        let before = self.phase;
        let pitch = u16::from_le_bytes([registers[0], registers[1]]);
        self.phase = before.wrapping_add(pitch as u32) & PHASE;
        let rose = !before & self.phase;
        self.noise_moving = self.noise_moving.saturating_sub(1);
        if self.noise_moving == 1 {
            self.move_noise(self.noise >> 22);
        }
        if rose & MOVES_NOISE != 0 {
            self.noise_moving = 3;
        }
        rose & TOP != 0
    }

    fn move_noise(&mut self, one: u32) {
        let new = (one ^ self.noise >> 17) & 1;
        self.noise = (self.noise << 1 | new) & NOISE;
    }

    /// The noise, as a wave of 12 bits. The lowest four are always 0.
    fn noise_wave(&self) -> u16 {
        NOISE_TAPS
            .iter()
            .fold(0, |wave, tap| wave << 1 | (self.noise >> tap & 1) as u16)
            << 4
    }

    /// Work out how high its wave is. `before` is how far the voice before it is through
    /// its own.
    fn shape(&mut self, registers: &[u8], before: u32) {
        let how = registers[4];
        let waves = how & 0xF0;
        // How far through its wave it is, of 4,096
        let at = (self.phase >> 12) as u16 & 0xFFF;
        let width = u16::from_le_bytes([registers[2], registers[3] & 0x0F]);
        let is_testing = how & control::TEST != 0;
        let is_high = core::mem::replace(&mut self.pulse_is_high, at >= width) || is_testing;
        if waves == 0 {
            // Nothing drives the wires, so they keep their level for a while.
            self.wave_stays = self.wave_stays.saturating_sub(1);
            if self.wave_stays == 0 {
                self.wave = 0;
            }
            return;
        }
        self.wave_stays = WAVE_STAYS;

        // The triangle is the only one that ring modulation changes, and the
        // sawtooth's switch turns that off.
        let turned = how & control::RING != 0 && how & control::SAWTOOTH == 0 && before & TOP == 0;
        let ringed = if turned { at ^ 0x800 } else { at };

        const SAWTOOTH_TRIANGLE: u8 = control::SAWTOOTH | control::TRIANGLE;
        const PULSE_TRIANGLE: u8 = control::PULSE | control::TRIANGLE;
        const PULSE_SAWTOOTH: u8 = control::PULSE | control::SAWTOOTH;
        const ALL_THREE: u8 = control::PULSE | SAWTOOTH_TRIANGLE;
        self.wave = match waves & !control::NOISE {
            _ if waves & control::PULSE != 0 && !is_high => 0,
            0 | control::PULSE => 0xFFF,
            control::TRIANGLE => triangle(ringed),
            control::SAWTOOTH => at,
            SAWTOOTH_TRIANGLE => TWO_WAVES[0][at as usize],
            PULSE_TRIANGLE => TWO_WAVES[1][ringed as usize],
            PULSE_SAWTOOTH => TWO_WAVES[2][at as usize],
            ALL_THREE => TWO_WAVES[3][at as usize],
            _ => unreachable!("every mix of three waves is above"),
        };
        if waves & control::NOISE != 0 {
            self.wave &= self.noise_wave();
            // With a pulse, one low bit is enough to drag down all the others.
            let with_pulse = waves == control::NOISE | control::PULSE;
            if with_pulse && self.noise_wave() != 0xFF0 {
                self.wave = 0;
            }
            // The other waves pull the bits behind the noise down too. That is why noise with
            // another wave soon goes silent. A pulse only manages it while they are moving.
            let pulls = !with_pulse || self.noise_moving > 0;
            if waves != control::NOISE && !is_testing && pulls {
                self.pull_noise_down();
            }
        }
        // So does the sawtooth's own top bit, which is the counter's.
        if waves & control::SAWTOOTH != 0 && self.wave & 0x800 == 0 {
            self.phase &= !TOP;
        }
    }

    /// Clear each bit behind the noise that a low bit of the wave is connected to.
    fn pull_noise_down(&mut self) {
        for (bit, tap) in NOISE_TAPS.iter().enumerate() {
            if self.wave & 0x800 >> bit == 0 {
                self.noise &= !(1 << tap);
            }
        }
    }

    /// A program wrote to its fifth register.
    fn control(&mut self, was: u8, now: u8) {
        self.envelope.hold(now & control::NOTE != 0);
        if was & control::TEST == 0 || now & control::TEST != 0 {
            return;
        }
        // It was held at its start and is let go. That moves the noise along by one, and
        // another wave may still be pulling at it if its switch never opened.
        self.held_at_start = 0;
        let low = control::TRIANGLE | control::SAWTOOTH;
        if was & now & control::NOISE != 0 {
            if was & now & low != 0 {
                self.noise &= !TAPPED;
            } else if was & now & control::PULSE != 0 && was & low != 0 {
                self.noise &= !WEAKLY_PULLED;
            }
        }
        self.move_noise(1);
    }
}

/// A triangle climbs for half of its wave and falls for the rest. `at` is how far it is, of
/// 4,096.
const fn triangle(at: u16) -> u16 {
    let up = at << 1 & 0xFFF;
    if at & 0x800 == 0 {
        up
    } else {
        up ^ 0xFFE
    }
}

/// How strongly each low bit pulls down the high ones around it, when two waves share the
/// chip's wires. The bit next to it is pulled this hard, and each one further on by this much of
/// that again. All in thousandths.
struct Pull {
    /// How hard the bits below pull.
    from_below: u32,
    /// How hard the bits above pull.
    from_above: u32,
    /// How much a high bit can take.
    limit: u32,
}

/// What comes out for each of the 4,096 places in a wave, when a program chooses several at
/// once: sawtooth and triangle, pulse and triangle, pulse and sawtooth, then all three. The
/// pulse is high here.
///
/// The waves share wires, and a low bit wins against a high one. It also drags down its
/// neighbors, so little is left. This rule is our own, with its numbers chosen to
/// match recordings of real chips: see `docs/testing.md`.
static TWO_WAVES: [[u16; 4096]; 4] = [SAWTOOTH_TRIANGLE, PULSE_TRIANGLE, PULSE_SAWTOOTH, ALL_THREE];
const SAWTOOTH_TRIANGLE: [u16; 4096] = combine(true, true, pull(450, 322, 222));
const PULSE_TRIANGLE: [u16; 4096] = combine(false, true, pull(898, 967, 2374));
const PULSE_SAWTOOTH: [u16; 4096] = combine(true, false, pull(940, 937, 2801));
const ALL_THREE: [u16; 4096] = combine(true, true, pull(844, 811, 1285));

const fn pull(from_below: u32, from_above: u32, limit: u32) -> Pull {
    Pull {
        from_below,
        from_above,
        limit,
    }
}

const fn combine(sawtooth: bool, triangle_too: bool, pull: Pull) -> [u16; 4096] {
    let mut waves = [0; 4096];
    let mut at = 0;
    while at < 4096 {
        let mut both = 0xFFF;
        if sawtooth {
            both &= at;
        }
        if triangle_too {
            // With a sawtooth, the triangle doesn't turn round.
            both &= if sawtooth {
                at << 1 & 0xFFF
            } else {
                triangle(at)
            };
        }
        waves[at as usize] = drag_down(both, &pull);
        at += 1;
    }
    waves
}

/// Take away the high bits that can't stand the pull of the low ones.
const fn drag_down(bits: u16, pull: &Pull) -> u16 {
    // Walk up and then down, adding up what the bits passed so far pull.
    let mut pulled = [0; 12];
    let (mut below, mut above) = (0, 0);
    let mut bit = 0;
    while bit < 12 {
        pulled[bit] += below;
        let is_low = (bits >> bit & 1 == 0) as u32;
        below = (below + is_low * 1000) * pull.from_below / 1000;
        let down = 11 - bit;
        pulled[down] += above;
        let is_low = (bits >> down & 1 == 0) as u32;
        above = (above + is_low * 1000) * pull.from_above / 1000;
        bit += 1;
    }
    let mut left = 0;
    bit = 0;
    while bit < 12 {
        if pulled[bit] < pull.limit {
            left |= bits & 1 << bit;
        }
        bit += 1;
    }
    left
}

/// Where the filter's edge is for every 256th number a program can choose, in waves a
/// second. In between, it follows a straight line.
///
/// Change these to sound like another chip. No two of the older ones are the same, as the filter
/// depends on how the chip came out of the factory. Published measurements go from about 220 to
/// 18,000 waves a second. These are where VICE has them, which we measured in what it plays: see
/// `docs/testing.md`.
pub const FILTER_EDGES: [u32; 9] = [
    280, 490, 2_500, 5_600, 8_900, 11_800, 14_400, 16_500, 18_000,
];

/// How much of a voice is left after the filter, in 16ths, even where it takes nothing away.
/// This is measured from VICE too.
const FILTER_KEEPS: i32 = 11;

/// How far from silence the chip's output rests, times the volume. This is a fault of the older
/// chip. Programs that play recordings by changing the volume rely on it, as without it there
/// would be nothing to hear.
const RESTS_AT: i64 = 1_000_000;

/// How much smaller to make the sum of the voices, so that all three fit in a sample.
const QUIETER: i64 = 1_600;

/// What a voice is playing, as [`Sid::note`] works it out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    /// How many waves a second. `None` for noise, which has no pitch.
    pub hertz: Option<f32>,
    /// How loud the note is, from 0 to 255.
    pub level: u8,
    /// Whether it is rising or fading.
    pub stage: Stage,
    /// The level it stays at while the program holds it, from 0 to 255.
    pub holds_at: u8,
    /// Whether it stays at `holds_at` until the program lets go. Otherwise it fades to nothing by
    /// itself.
    pub holds: bool,
}

/// Why a voice plays nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Silence {
    /// The program let go of its note, which has faded away. Or there never was one.
    Over,
    /// The program still holds its note, but it has faded to nothing.
    Faded,
    /// Its note was just started, and hasn't begun to rise.
    Starting,
    /// No wave is chosen.
    NoWave,
    /// The program holds the wave at its start, with the test bit.
    Stopped,
    /// Its pitch is 0, so its wave never moves.
    Still,
    /// Its pulse is always high, as its width is 0.
    Flat,
    /// The bits behind its noise are all 0. Another wave pulled them down.
    Stuck,
    /// The third voice is switched off, for programs that only want to read it.
    Off,
    /// It goes into the filter, and none of the filter's parts are passed on.
    Filtered,
    /// The volume of the whole chip is 0.
    Quiet,
}

/// The sound chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sid {
    /// The registers, as programs last wrote them. Seven for each voice, then the filter
    /// and the volume.
    pub registers: [u8; 32],
    /// The three voices.
    pub voices: [Voice; 3],
    /// The last value on the chip's wires. Programs get this when they read a register that
    /// can only be written.
    pub bus: u8,
    /// How many cycles until that has faded.
    pub bus_stays: u16,
    /// What was last written to it, oldest first.
    pub writes: VecDeque<RegisterWrite>,
    /// How many writes to keep.
    pub most_writes: usize,
}

impl Default for Sid {
    fn default() -> Self {
        Self {
            registers: [0; 32],
            voices: [Voice::default(); 3],
            bus: 0,
            bus_stays: 0,
            writes: VecDeque::new(),
            most_writes: 64,
        }
    }
}

/// Pass on what is below the filter's edge.
const LOW: u8 = 0x10;
/// Pass on what is near it.
const MIDDLE: u8 = 0x20;
/// Pass on what is above it.
const HIGH: u8 = 0x40;
/// Leave out the third voice, unless it goes through the filter. For programs that only
/// want to read it.
const THIRD_OFF: u8 = 0x80;

/// The voice that can start a voice's wave over, or turn its triangle upside down: the one before
/// it, and the third for the first.
const fn before(voice: usize) -> usize {
    (voice + 2) % 3
}

impl Sid {
    /// Press the reset button. Everything stops. Where the voices are in their waves stays, and
    /// so does the list of writes.
    pub fn reset(&mut self) {
        let phases = self.voices.map(|voice| voice.phase);
        let was = core::mem::take(self);
        self.writes = was.writes;
        self.most_writes = was.most_writes;
        for (voice, phase) in self.voices.iter_mut().zip(phases) {
            voice.phase = phase;
        }
    }

    /// How high each voice's wave is right now, times how loud its note is, in the order of
    /// [`VOICES`]. This is for drawing. The chip mixes finer numbers.
    pub fn levels(&self) -> Levels {
        let mut levels = [0; MOST_VOICES];
        for (level, voice) in levels.iter_mut().zip(&self.voices) {
            *level = ((voice.wave as u32 * voice.envelope.level as u32) >> 12) as u8;
        }
        levels
    }

    /// What a voice is playing, or why nothing is heard from it. This is worked out from its
    /// registers and counters, as the chip does it. Muting has nothing to do with it.
    pub fn note(&self, voice: usize) -> Result<Note, Silence> {
        let envelope = &self.voices[voice].envelope;
        let registers = &self.registers[voice * 7..voice * 7 + 7];
        let how = registers[4];
        let waves = how & 0xF0;
        let holds_at = (registers[6] >> 4) * 17;
        if envelope.level == 0 {
            return Err(if !envelope.held {
                Silence::Over
            } else if envelope.held_for < 3 || envelope.stage == Stage::Attack {
                Silence::Starting
            } else {
                Silence::Faded
            });
        }
        let is_filtered = self.filtered()[voice];
        if waves == 0 {
            return Err(Silence::NoWave);
        }
        // A triangle that stands still is still turned over by the voice that rings it.
        let is_rung = self.is_rung(voice) && self.moves(before(voice)).is_ok();
        if !is_rung {
            self.moves(voice)?;
        }
        if waves == control::PULSE && registers[2] == 0 && registers[3] & 0x0F == 0 {
            return Err(Silence::Flat);
        }
        if waves & control::NOISE != 0 && self.voices[voice].noise & TAPPED == 0 {
            return Err(Silence::Stuck);
        }
        let mixing = self.registers[0x18];
        if mixing & 0x0F == 0 {
            return Err(Silence::Quiet);
        }
        if is_filtered && mixing & (LOW | MIDDLE | HIGH) == 0 {
            return Err(Silence::Filtered);
        }
        if voice == 2 && !is_filtered && mixing & THIRD_OFF != 0 {
            return Err(Silence::Off);
        }
        Ok(Note {
            hertz: (waves & control::NOISE == 0).then(|| self.hertz(voice)),
            level: envelope.level,
            stage: envelope.stage,
            holds_at,
            // From below that level, it only fades.
            holds: envelope.held
                && holds_at > 0
                && (envelope.stage == Stage::Attack || envelope.level >= holds_at),
        })
    }

    /// Whether a voice goes through its wave, or why it stands still.
    fn moves(&self, voice: usize) -> Result<(), Silence> {
        let registers = &self.registers[voice * 7..];
        if registers[4] & control::TEST != 0 {
            Err(Silence::Stopped)
        } else if registers[0] == 0 && registers[1] == 0 {
            Err(Silence::Still)
        } else {
            Ok(())
        }
    }

    /// Whether the voice before it turns its triangle over. (Known as ring modulation)
    fn is_rung(&self, voice: usize) -> bool {
        const HOW: u8 = control::RING | control::TRIANGLE | control::SAWTOOTH;
        self.registers[voice * 7 + 4] & HOW == control::RING | control::TRIANGLE
    }

    /// How many times a second a voice's wave comes round.
    fn hertz(&self, voice: usize) -> f32 {
        let of = |voice: usize, register: usize| self.registers[voice * 7 + register];
        let pitch = |voice| u16::from_le_bytes([of(voice, 0), of(voice, 1)]);
        let (how, other) = (of(voice, 4), before(voice));
        // One that is started over by another comes round as often as that one does.
        // So does one that only moves because the other turns it over.
        let follows = self.moves(other).is_ok()
            && (how & control::SYNC != 0 || self.is_rung(voice) && self.moves(voice).is_err());
        let pitch = pitch(if follows { other } else { voice });
        // Another wave drags down the sawtooth's top bit. That is the counter's own, so it goes round
        // in half the time.
        let is_mixed = how & control::SAWTOOTH != 0 && how & 0xD0 != 0;
        let times = if is_mixed && !follows { 2.0 } else { 1.0 };
        times * pitch as f32 * CYCLES_PER_SECOND as f32 / (PHASE + 1) as f32
    }

    /// Note a write, and forget the oldest one if there are too many.
    pub fn remember(&mut self, write: RegisterWrite) {
        self.writes.push_back(write);
        while self.writes.len() > self.most_writes {
            self.writes.pop_front();
        }
    }

    /// Which of the voices go through the filter, in the order of [`VOICES`].
    pub fn filtered(&self) -> [bool; 3] {
        [0, 1, 2].map(|voice| self.registers[0x17] >> voice & 1 != 0)
    }

    /// Where the filter's edge is, in waves a second.
    pub fn filter_edge(&self) -> u32 {
        let number = (self.registers[0x16] as u32) << 3 | self.registers[0x15] as u32 & 7;
        let (at, past) = (number as usize / 256, number % 256);
        let (edge, next) = (FILTER_EDGES[at], FILTER_EDGES[at + 1]);
        // Someone may have made the table go down.
        (edge * (256 - past) + next * past) / 256
    }

    /// How much of a pure tone's strength gets through the filter: 0 for nothing and 1 for all of
    /// it. This is for drawing what the filter does. Strength goes with the square of how far
    /// a wave swings, so half as far is a quarter.
    pub fn filter_passes(&self, hertz: f32) -> f32 {
        let how = self.registers[0x18];
        let part = |bit: u8| (how & bit != 0) as u8 as f32;
        let resists = self.filter_resists() as f32 / 1024.0;
        // How far above its edge the tone is
        let past = hertz / self.filter_edge().max(1) as f32;
        let square = past * past;
        // The low part and the high one swing against each other, and the middle one is a
        // quarter of a wave away from both.
        let along = part(LOW) - part(HIGH) * square;
        let across = part(MIDDLE) * past;
        let over = (1.0 - square) * (1.0 - square) + square * resists * resists;
        let keeps = FILTER_KEEPS as f32 / 16.0;
        keeps * keeps * (along * along + across * across) / over
    }

    /// How little the filter rings at its edge, for [`ChipFilter::pass`]. Programs choose from 16
    /// strengths, and even the last only rings a little on the older chip.
    pub fn filter_resists(&self) -> i64 {
        ChipFilter::GENTLE - (self.registers[0x17] >> 4) as i64 * 60
    }

    /// Mix the voices as the chip does, leaving out the muted ones. 0 is silence. `filter` is what
    /// its filter remembers.
    pub fn mix(&self, muted: [bool; MOST_VOICES], filter: &mut ChipFilter) -> i32 {
        let how = self.registers[0x18];
        let filtered = self.filtered();
        let (mut straight, mut through) = (0, 0);
        for (number, voice) in self.voices.iter().enumerate() {
            if muted[number] {
            } else if filtered[number] {
                through += voice.output();
            } else if number != 2 || how & THIRD_OFF == 0 {
                straight += voice.output();
            }
        }
        let mut sum = straight as i64;
        // When nothing goes in and it has settled, there is nothing to work out.
        if through != 0 || *filter != ChipFilter::default() {
            let follows = ChipFilter::follows(self.filter_edge(), CYCLES_PER_SECOND as u32);
            through = through * FILTER_KEEPS / 16;
            let (low, middle, high) = filter.pass(through, follows, self.filter_resists());
            for (part, bit) in [(low, LOW), (middle, MIDDLE), (high, HIGH)] {
                if how & bit != 0 {
                    sum += part as i64;
                }
            }
            if [through, low, middle] == [0; 3] {
                *filter = ChipFilter::default();
            }
        }
        let volume = (how & 0x0F) as i64;
        ((sum + RESTS_AT) * volume / QUIETER) as i32
    }

    /// Run one of the processor's cycles.
    pub fn tick(&mut self) {
        let registers = self.registers;
        let of = |voice: usize| &registers[voice * 7..voice * 7 + 7];
        let mut rose = [false; 3];
        for (number, voice) in self.voices.iter_mut().enumerate() {
            let mine = of(number);
            voice.envelope.tick([mine[5], mine[6]]);
            rose[number] = voice.step(mine);
        }
        let is_synced = |voice: usize| of(voice)[4] & control::SYNC != 0 && rose[before(voice)];
        for (number, voice) in self.voices.iter_mut().enumerate() {
            // One that is being started over itself doesn't start another.
            if is_synced(number) && !is_synced(before(number)) {
                voice.phase = 0;
            }
        }
        let phases = self.voices.map(|voice| voice.phase);
        for (number, voice) in self.voices.iter_mut().enumerate() {
            voice.shape(of(number), phases[before(number)]);
        }
        self.bus_stays = self.bus_stays.saturating_sub(1);
        if self.bus_stays == 0 {
            self.bus = 0;
        }
    }

    /// What reading a register would give. Changes nothing.
    pub fn peek(&self, register: u8) -> u8 {
        match register & 0x1F {
            // The paddles, with none plugged in.
            0x19 | 0x1A => 0xFF,
            0x1B => (self.voices[2].wave >> 4) as u8,
            0x1C => self.voices[2].envelope.shown,
            _ => self.bus,
        }
    }

    pub(crate) fn read(&mut self, register: u8) -> u8 {
        let value = self.peek(register);
        if matches!(register & 0x1F, 0x19..=0x1C) {
            self.keep_on_bus(value);
        }
        value
    }

    pub(crate) fn write(&mut self, register: u8, value: u8) {
        let register = register as usize & 0x1F;
        let was = core::mem::replace(&mut self.registers[register], value);
        self.keep_on_bus(value);
        if register < 21 && register % 7 == 4 {
            self.voices[register / 7].control(was, value);
        }
    }

    fn keep_on_bus(&mut self, value: u8) {
        self.bus = value;
        self.bus_stays = BUS_STAYS;
    }
}
