//! Collecting what a machine plays, for an app to put through its speakers.
//!
//! A sound chip can change its mind on every clock cycle, well over a million times a
//! second. Speakers want far fewer numbers, usually 48,000. Taking the nearest
//! level each time adds notes that were never played, as film makes wheels turn
//! backwards. So each change is drawn as a small smooth curve instead of a sharp
//! edge, across the 16 samples around it. (These are known as band-limited steps)

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// The most voices a machine can have.
pub const MOST_VOICES: usize = 8;

/// One level for each voice, in the order of
/// [`Machine::voices`](crate::Machine::voices). The rest are 0.
pub type Levels = [u8; MOST_VOICES];

/// One of the voices a sound chip plays with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundVoice {
    /// What to call it, such as `"Triangle"`.
    pub name: &'static str,
    /// The highest level it can have, for drawing its wave.
    pub highest: u8,
}

/// Telling a chip something, by writing to one of its registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterWrite {
    /// The clock cycle it happened in.
    pub cycle: u64,
    /// Where the instruction that did it is, or `None` if an app did it with
    /// [`Machine::bus_write`](crate::Machine::bus_write).
    pub instruction: Option<u16>,
    /// The bank that instruction is in, if there are several.
    pub instruction_bank: Option<u16>,
    /// The address it wrote to.
    pub address: u16,
    /// What it wrote there.
    pub value: u8,
}

/// What a machine plays, as samples for an app to take. Off until an app asks.
///
/// It belongs to whoever is listening, and not to the machine. Nothing here
/// changes what a program does, and [`History::back`](crate::History::back)
/// leaves it as it is.
///
/// ```
/// use emu6502_machine::Sound;
///
/// // A machine of 1,000,000 cycles a second, whose one voice goes up and down
/// // every 1,000 cycles. That is 500 waves a second.
/// let mut sound = Sound::new(1_000_000);
/// sound.enabled = true;
/// for cycle in 0..100_000 {
///     let level = if cycle / 1_000 % 2 == 0 { 15 } else { 0 };
///     sound.hear([level, 0, 0, 0, 0, 0, 0, 0], |levels| levels[0] as i32 * 1_000);
/// }
/// // A tenth of a second, ready to take.
/// let samples: Vec<i16> = sound.samples.drain(..).collect();
/// assert_eq!(samples.len(), 4_800);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    /// While false, nothing is collected.
    pub enabled: bool,
    /// How many samples to make for each second of the machine's own time. To
    /// play a machine at half speed, ask for twice as many: everything then sounds
    /// an octave lower. There is never more than one for each cycle.
    pub rate: u32,
    /// How many clock cycles the machine runs each second.
    pub clock: u32,
    /// The samples that are ready, oldest first, for the app to take away.
    pub samples: VecDeque<i16>,
    /// The most samples to keep. When there are more, the oldest go.
    pub limit: usize,
    /// Voices the app doesn't want to hear. `recent` still has them.
    pub muted: [bool; MOST_VOICES],
    /// Every voice's level at each of the latest samples, oldest first, for
    /// drawing their waves.
    pub recent: VecDeque<Levels>,
    /// How many samples `recent` goes back.
    pub recent_limit: usize,
    /// What the wiring after the chip takes away, in order.
    pub filters: Vec<Filter>,
    /// What the filter inside the chip remembers, if it has one that programs control.
    pub chip_filter: ChipFilter,
    /// The levels it last heard, and what was muted then. `None` before it
    /// has heard any.
    pub heard: Option<(Levels, [bool; MOST_VOICES])>,
    /// Those levels mixed together.
    pub level: i32,
    /// How far it is towards the next sample. It is there at `clock`.
    pub progress: u64,
    /// The smooth wave at the last sample, before the filters. It counts in very
    /// small parts, of which a sample's 1 has 2 to the power of 23.
    pub wave: i64,
    /// How much that wave will change by at each of the next samples, from
    /// curves that aren't finished.
    pub coming: [i64; CURVE],
}

impl Sound {
    /// Nothing yet, from a machine with this many clock cycles a second.
    pub fn new(clock: u32) -> Self {
        Self {
            enabled: false,
            rate: 48_000,
            clock,
            samples: VecDeque::new(),
            limit: 96_000,
            muted: [false; MOST_VOICES],
            recent: VecDeque::new(),
            recent_limit: 800,
            filters: Vec::new(),
            chip_filter: ChipFilter::default(),
            heard: None,
            level: 0,
            progress: 0,
            wave: 0,
            coming: [0; CURVE],
        }
    }

    /// Listen for one clock cycle. Machines call this for you.
    ///
    /// `mix` turns the levels of the voices into one, as the machine's wiring
    /// does. It should be 0 for silence, and from -32,768 to 32,767. It is only
    /// asked when something changed, and hears 0 for muted voices.
    pub fn hear(&mut self, levels: Levels, mix: impl FnOnce(Levels) -> i32) {
        if !self.enabled {
            self.heard = None;
            return;
        }
        if self.heard != Some((levels, self.muted)) {
            let mut audible = levels;
            for (level, muted) in audible.iter_mut().zip(self.muted) {
                if muted {
                    *level = 0;
                }
            }
            let level = mix(audible);
            if self.heard.is_none() {
                self.begin_at(level);
            } else {
                self.change_to(level);
            }
            self.heard = Some((levels, self.muted));
        }
        self.advance(levels);
    }

    /// Listen for one clock cycle to a chip that mixes its voices itself, from finer
    /// numbers than `levels` or through a filter of its own.
    ///
    /// `mix` gets which voices to leave out, and what that filter remembers. That is kept
    /// here because it depends on who is listening: muting a voice changes it. It is asked
    /// on every cycle, and should give 0 for silence and at most 32,767.
    pub fn hear_mixed(
        &mut self,
        levels: Levels,
        mix: impl FnOnce([bool; MOST_VOICES], &mut ChipFilter) -> i32,
    ) {
        if !self.enabled {
            self.heard = None;
            return;
        }
        if self.heard.is_none() {
            self.chip_filter = ChipFilter::default();
            let level = mix(self.muted, &mut self.chip_filter);
            self.begin_at(level);
        } else {
            let level = mix(self.muted, &mut self.chip_filter);
            if level != self.level {
                self.change_to(level);
            }
        }
        self.heard = Some((levels, self.muted));
        self.advance(levels);
    }

    /// Move on by a cycle, and finish a sample if it is time for one.
    fn advance(&mut self, levels: Levels) {
        let clock = self.clock.max(1) as u64;
        let rate = self.rate.min(self.clock) as u64;
        self.progress = self.progress.saturating_add(rate);
        if self.progress >= clock {
            self.progress -= clock;
            self.finish_sample(levels);
        }
    }

    /// Start from a level as if it had always been there, so that switching on
    /// makes no click.
    fn begin_at(&mut self, level: i32) {
        self.level = level;
        self.wave = (level as i64) << WAVE_BITS;
        self.coming = [0; CURVE];
        let mut steady = level;
        for filter in &mut self.filters {
            filter.smooth = steady.saturating_mul(1 << SMOOTH_BITS);
            // A level that never changes is as low as sound gets.
            if filter.cuts == Cut::Below {
                steady = 0;
            }
        }
    }

    /// Add a curve that leads from the level now to another.
    fn change_to(&mut self, level: i32) {
        let by = level as i64 - self.level as i64;
        self.level = level;
        // Where it is between two samples picks the curve. That falls between
        // two of the ready-made ones, so blend those.
        let clock = self.clock.max(1) as u64;
        let progress = self.progress.min(clock - 1);
        let place = progress * PLACES as u64 * BLENDS / clock;
        let (at, blend) = ((place / BLENDS) as usize, (place % BLENDS) as i64);
        for (sample, coming) in self.coming.iter_mut().enumerate() {
            let (one, next) = (CURVES[at][sample] as i64, CURVES[at + 1][sample] as i64);
            let part = one * BLENDS as i64 + (next - one) * blend;
            *coming = coming.wrapping_add(part * by);
        }
    }

    fn finish_sample(&mut self, levels: Levels) {
        self.wave = self.wave.wrapping_add(self.coming[0]);
        self.coming[0] = 0;
        self.coming.rotate_left(1);
        // A curve swings a little past where it is going, so leave room.
        let mut sample = (self.wave >> WAVE_BITS).clamp(-0x10000, 0x10000) as i32;
        for filter in &mut self.filters {
            sample = filter.pass(sample, self.rate);
        }
        self.samples
            .push_back(sample.clamp(i16::MIN as i32, i16::MAX as i32) as i16);
        while self.samples.len() > self.limit {
            self.samples.pop_front();
        }
        self.recent.push_back(levels);
        while self.recent.len() > self.recent_limit {
            self.recent.pop_front();
        }
    }
}

/// What a filter inside a sound chip remembers from one cycle to the next.
///
/// It splits sound into three: what is lower than its edge, what is near it, and what is
/// higher. Each cycle, the low part follows the middle one, and the middle one follows the high
/// one. (Known as a state-variable filter)
///
/// ```
/// use emu6502_machine::ChipFilter;
///
/// let mut filter = ChipFilter::default();
/// // An edge of 1,000 waves a second, on a chip that runs a million cycles a second.
/// let follows = ChipFilter::follows(1_000, 1_000_000);
/// let mut low = 0;
/// for _ in 0..10_000 {
///     (low, _, _) = filter.pass(5_000, follows, ChipFilter::GENTLE);
/// }
/// // A level that never changes is as low as sound gets, so all of it is there.
/// assert_eq!(low, 5_000);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChipFilter {
    /// The part below its edge, in 4096ths.
    pub low: i64,
    /// The part near its edge, in 4096ths.
    pub middle: i64,
}

impl ChipFilter {
    /// The `resists` for a filter that is smooth and has no peak at its edge: the square root of
    /// 2, in 1024ths.
    pub const GENTLE: i64 = 1_448;

    /// How far its parts follow each other in a cycle, for an edge at `hertz` on a chip of `clock`
    /// cycles a second: 2π × `hertz` / `clock`, in 2 to the power of 20ths.
    pub const fn follows(hertz: u32, clock: u32) -> i64 {
        // 2π is 6434 / 1024.
        let follows = hertz as u64 * 6434 * 1024 / if clock == 0 { 1 } else { clock as u64 };
        // Past this it would swing ever further.
        if follows > 1 << 20 {
            1 << 20
        } else {
            follows as i64
        }
    }

    /// Put one cycle's level through it, and get the low, middle and high parts.
    ///
    /// The smaller `resists` is, in 1024ths, the more it rings: the part at its edge then
    /// comes out louder than it went in. (Known as resonance)
    pub fn pass(&mut self, level: i32, follows: i64, resists: i64) -> (i32, i32, i32) {
        // More than any chip's levels need. It keeps the sums below from overflowing.
        const MOST: i64 = 1 << 40;
        let low = self.low.clamp(-MOST, MOST);
        let middle = self.middle.clamp(-MOST, MOST);
        self.low = low + ((middle * follows) >> 20);
        let high = ((level as i64) << SMOOTH_BITS) - self.low - ((middle * resists) >> 10);
        self.middle = middle + ((high.clamp(-MOST, MOST) * follows) >> 20);
        let whole = |part: i64| {
            let rounded = (part + (1 << (SMOOTH_BITS - 1))) >> SMOOTH_BITS;
            rounded.clamp(i32::MIN as i64, i32::MAX as i64) as i32
        };
        (whole(self.low), whole(self.middle), whole(high))
    }
}

/// Which side of a pitch a [`Filter`] takes away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    /// Everything lower. (A high-pass filter)
    Below,
    /// Everything higher. (A low-pass filter)
    Above,
}

/// Takes away part of the sound, as one resistor and one capacitor in a
/// machine's wiring do. It is gentle: the further past its edge a sound is, the
/// quieter it gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    /// Which side it takes away.
    pub cuts: Cut,
    /// Where its edge is, in waves a second.
    pub hertz: u32,
    /// The sound with everything above the edge smoothed out, in 4096ths.
    pub smooth: i32,
}

impl Filter {
    /// Take away what is lower than this.
    pub fn below(hertz: u32) -> Self {
        Self {
            cuts: Cut::Below,
            hertz,
            smooth: 0,
        }
    }

    /// Take away what is higher than this.
    pub fn above(hertz: u32) -> Self {
        Self {
            cuts: Cut::Above,
            ..Self::below(hertz)
        }
    }

    /// Put one sample through it, at `rate` samples a second.
    fn pass(&mut self, sample: i32, rate: u32) -> i32 {
        let distance = ((sample as i64) << SMOOTH_BITS) - self.smooth as i64;
        let step = (distance * self.follows(rate)) >> FOLLOW_BITS;
        self.smooth = (self.smooth as i64 + step) as i32;
        let smooth = self.smooth >> SMOOTH_BITS;
        match self.cuts {
            Cut::Below => sample - smooth,
            Cut::Above => smooth,
        }
    }

    /// How much of the way to a new level `smooth` goes in one sample: 1 less e to
    /// the power of -2π × `hertz` / `rate`. This works that out in whole numbers,
    /// as the 1024th power of a number just below 1, which is ten squarings.
    fn follows(&self, rate: u32) -> i64 {
        const ONE: u64 = 1 << 32;
        // 2π is 6434 / 1024.
        let part = self.hertz as u64 * 6434 * (ONE >> 20) / rate.max(1) as u64;
        let mut stays = ONE.saturating_sub(part);
        for _ in 0..10 {
            // Both are at most ONE, whose square just doesn't fit.
            stays = ((stays as u128 * stays as u128) >> 32) as u64;
        }
        ((ONE - stays) >> (32 - FOLLOW_BITS)) as i64
    }
}

/// How many samples each curve is spread across.
const CURVE: usize = 16;
/// How many places between two samples there is a ready-made curve for.
const PLACES: usize = 64;
/// How many places there are between two of those, for blending them.
const BLENDS: u64 = 256;
/// How high a ready-made curve climbs in all.
const CLIMB: i32 = 1 << 15;
/// `wave` counts in parts of `CLIMB` × `BLENDS` to a sample's 1.
const WAVE_BITS: u32 = 15 + 8;
/// [`Filter::smooth`] counts in parts of this many bits.
const SMOOTH_BITS: u32 = 12;
/// So does [`Filter::follows`].
const FOLLOW_BITS: u32 = 24;

/// How much a curve climbs at each sample, for a change at each place between two
/// samples. The compiler works these out, so nothing needs a math library.
static CURVES: [[i32; CURVE]; PLACES + 1] = curves();

/// A sharp edge holds every pitch, up to ones no sample can. A curve that holds
/// only the lower ones climbs by `sin(x) / x`. That goes on forever, so it is
/// faded out to fit in 16 samples. (This is a windowed sinc, with a Blackman
/// window)
const fn curves() -> [[i32; CURVE]; PLACES + 1] {
    use core::f64::consts::PI;
    /// The highest pitch it holds, as a part of the highest a sample can.
    const HIGHEST: f64 = 0.84;
    const HALF: f64 = (CURVE / 2) as f64;

    let mut curves = [[0; CURVE]; PLACES + 1];
    let mut place = 0;
    while place <= PLACES {
        let middle = HALF - 1.0 + place as f64 / PLACES as f64;
        let mut climbs = [0.0; CURVE];
        let mut whole = 0.0;
        let mut at = 0;
        while at < CURVE {
            // How far from the middle, where the edge would have been.
            let away = at as f64 - middle;
            let x = PI * HIGHEST * away;
            let wave = if away == 0.0 { 1.0 } else { sine(x) / x };
            let turn = PI * away / HALF;
            let fade = 0.42 + 0.5 * cosine(turn) + 0.08 * cosine(2.0 * turn);
            climbs[at] = wave * fade;
            whole += climbs[at];
            at += 1;
        }
        // Round so that every curve climbs by exactly as much.
        let mut left = CLIMB;
        at = 0;
        while at < CURVE {
            let climb = climbs[at] / whole * CLIMB as f64;
            curves[place][at] = (climb + if climb < 0.0 { -0.5 } else { 0.5 }) as i32;
            left -= curves[place][at];
            at += 1;
        }
        curves[place][CURVE / 2 - 1] += left;
        place += 1;
    }
    curves
}

const fn cosine(x: f64) -> f64 {
    sine(x + core::f64::consts::FRAC_PI_2)
}

/// By adding up x - x³/3! + x⁵/5! and so on. (Its Taylor series)
const fn sine(x: f64) -> f64 {
    use core::f64::consts::TAU;
    // It repeats, and the sum is most exact near 0.
    let turns = x / TAU;
    let nearest = (turns + if turns < 0.0 { -0.5 } else { 0.5 }) as i64;
    let x = x - nearest as f64 * TAU;
    let mut term = x;
    let mut sum = x;
    let mut n = 2.0;
    while n < 28.0 {
        term *= -x * x / (n * (n + 1.0));
        sum += term;
        n += 2.0;
    }
    sum
}
