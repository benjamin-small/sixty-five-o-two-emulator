//! The chip that counts time.

/// How often each second the timer counts.
pub const COUNTS_PER_SECOND: u64 = 1_193_182;

/// The timer, an 8253 with three channels.
///
/// Channel 0 interrupts the program 18.2 times a second unless the program asks for another
/// speed. Channel 2 is for the speaker, and programs also measure with it. It has no clock of
/// its own: all its time comes from how many ticks the PC ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    /// The three channels.
    pub channels: [Channel; 3],
    /// The tick at which channel 0 interrupts next. `u64::MAX` for never.
    pub next: u64,
    /// The part of a tick that was left over, so that the timer is right over a long time. In
    /// parts of a tick that depend on [`COUNTS_PER_SECOND`].
    pub remainder: u64,
    /// What was written to port 61h. Its lowest two bits let channel 2 reach the speaker.
    pub speaker: u8,
}

/// One of the timer's channels, which counts down again and again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    /// Where it starts to count from, 1 to 65536.
    pub from: u32,
    /// The number for after this round, if it was changed in the middle of one.
    pub later: Option<u32>,
    /// The tick at which it started.
    pub started: u64,
    /// How it counts. 2 and 3 repeat, and 0 stops at the end.
    pub mode: u8,
    /// Which halves of a number a program reads and writes: 1 for the low one, 2 for the high
    /// one, and 3 for first the low one and then the high one.
    pub halves: u8,
    /// The low half of a number that is being written.
    pub written: Option<u8>,
    /// Whether the high half is read next.
    pub reads_high: bool,
    /// A count that was held for reading.
    pub held: Option<u16>,
    /// Whether it still waits for its first number.
    pub is_waiting: bool,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            from: 0x1_0000,
            later: None,
            started: 0,
            mode: 3,
            halves: 3,
            written: None,
            reads_high: false,
            held: None,
            is_waiting: false,
        }
    }
}

impl Channel {
    /// What it has counted down to at a tick.
    pub fn count(&self, now: u64, ticks_per_second: u64) -> u16 {
        let ticks = now.saturating_sub(self.started) as u128;
        let counted = ticks * COUNTS_PER_SECOND as u128 / ticks_per_second.max(1) as u128;
        let from = self.from.max(1) as u128;
        let left = match self.mode {
            2 => from - counted % from,
            // It goes down by two, and around twice for each interrupt.
            3 => from - counted * 2 % from,
            _ => (from + 0x1_0000 - counted % 0x1_0000) % 0x1_0000,
        };
        left as u16
    }

    /// Whether its output is on at a tick.
    pub fn is_on(&self, now: u64, ticks_per_second: u64) -> bool {
        let ticks = now.saturating_sub(self.started) as u128;
        let counted = ticks * COUNTS_PER_SECOND as u128 / ticks_per_second.max(1) as u128;
        let from = self.from.max(1) as u128;
        match self.mode {
            3 => counted % from < from.div_ceil(2),
            2 => counted % from != from - 1,
            _ => !self.is_waiting && counted >= from,
        }
    }
}

/// The tick for the same moment after the PC's clock changed from one speed to another. `MAX`
/// stands for never, and stays.
pub(crate) fn rescale(tick: u64, old: u64, new: u64) -> u64 {
    match tick {
        u64::MAX => tick,
        // Rounded up, so that time never goes back.
        _ => (tick as u128 * new as u128).div_ceil(old as u128) as u64,
    }
}

impl Timer {
    /// As the BIOS leaves it, for a PC with this speed.
    pub fn new(ticks_per_second: u64) -> Self {
        let mut timer = Self {
            channels: core::array::from_fn(|_| Channel::default()),
            next: 0,
            remainder: 0,
            speaker: 0,
        };
        timer.advance(ticks_per_second);
        timer
    }

    /// Set the next interrupt one round after the last.
    fn advance(&mut self, ticks_per_second: u64) {
        let ticks = self.channels[0].from as u64 * ticks_per_second + self.remainder;
        // A very slow PC would have several in one tick.
        self.next = self.next.saturating_add((ticks / COUNTS_PER_SECOND).max(1));
        self.remainder = ticks % COUNTS_PER_SECOND;
    }

    /// Go on at the same time after the PC's clock changed from one speed to another.
    pub(crate) fn rescale(&mut self, old: u64, new: u64) {
        for channel in &mut self.channels {
            channel.started = rescale(channel.started, old, new);
        }
        if self.next != u64::MAX {
            let parts = self.next as u128 * COUNTS_PER_SECOND as u128 + self.remainder as u128;
            let parts = (parts * new as u128).div_ceil(old as u128);
            self.next = (parts / COUNTS_PER_SECOND as u128) as u64;
            self.remainder = (parts % COUNTS_PER_SECOND as u128) as u64;
        }
    }

    /// Whether channel 0 has interrupted since it was last asked, at a tick.
    pub fn take(&mut self, now: u64, ticks_per_second: u64) -> bool {
        if now < self.next {
            return false;
        }
        let channel = &mut self.channels[0];
        if !matches!(channel.mode, 2 | 3) {
            self.next = u64::MAX;
            return true;
        }
        if let Some(from) = channel.later.take() {
            channel.from = from;
            channel.started = self.next;
        }
        self.advance(ticks_per_second);
        if self.next <= now {
            // Far too late, as when an app has changed the time. Go on from here.
            self.next = now;
            self.advance(ticks_per_second);
        }
        true
    }

    /// Read one of the ports 40h to 43h.
    pub fn input(&mut self, port: u16, now: u64, ticks_per_second: u64) -> u8 {
        let Some(channel) = self.channels.get_mut(port as usize & 3) else {
            return 0xFF;
        };
        let count = channel.held.unwrap_or(channel.count(now, ticks_per_second));
        let [low, high] = count.to_le_bytes();
        let gives_high = match channel.halves {
            1 => false,
            2 => true,
            _ => {
                channel.reads_high = !channel.reads_high;
                !channel.reads_high
            }
        };
        if gives_high || channel.halves != 3 {
            channel.held = None;
        } else {
            // Both halves have to be from the same moment.
            channel.held = Some(count);
        }
        if gives_high {
            high
        } else {
            low
        }
    }

    /// Write to one of the ports 40h to 43h.
    pub fn output(&mut self, port: u16, value: u8, now: u64, ticks_per_second: u64) {
        let index = port as usize & 3;
        if index == 3 {
            self.control(value, now, ticks_per_second);
            return;
        }
        let channel = &mut self.channels[index];
        let number = match (channel.halves, channel.written.take()) {
            (1, _) => value as u32,
            (2, _) => (value as u32) << 8,
            (_, Some(low)) => u16::from_le_bytes([low, value]) as u32,
            (_, None) => {
                channel.written = Some(value);
                return;
            }
        };
        let from = if number == 0 { 0x1_0000 } else { number };
        if !channel.is_waiting && matches!(channel.mode, 2 | 3) && index == 0 {
            channel.later = Some(from);
            return;
        }
        channel.from = from;
        channel.later = None;
        channel.started = now;
        channel.is_waiting = false;
        if index == 0 {
            self.next = now;
            self.remainder = 0;
            self.advance(ticks_per_second);
        }
    }

    /// Choose how a channel counts, or hold its count for reading.
    fn control(&mut self, value: u8, now: u64, ticks_per_second: u64) {
        let index = value as usize >> 6;
        let Some(channel) = self.channels.get_mut(index) else {
            return;
        };
        let halves = value >> 4 & 3;
        if halves == 0 {
            let count = channel.count(now, ticks_per_second);
            channel.held.get_or_insert(count);
            return;
        }
        // 6 and 7 are the same as 2 and 3.
        let mode = value >> 1 & 7;
        *channel = Channel {
            from: channel.from,
            started: channel.started,
            mode: if mode > 5 { mode - 4 } else { mode },
            halves,
            is_waiting: true,
            ..Channel::default()
        };
        if index == 0 {
            self.next = u64::MAX;
        }
    }

    /// Read port 61h.
    pub fn read_speaker(&self, now: u64, ticks_per_second: u64) -> u8 {
        // Memory is refreshed about 66,000 times a second. Programs wait by watching that.
        let refreshes = now as u128 * 66_288 / ticks_per_second.max(1) as u128;
        let is_on = self.channels[2].is_on(now, ticks_per_second);
        self.speaker & 0x0F | (refreshes as u8 & 1) << 4 | (is_on as u8) << 5
    }
}
