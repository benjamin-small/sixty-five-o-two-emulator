//! The 6526 "complex interface adapter": two timers, a clock and 16 input and
//! output pins. The C64 has two of these chips.
//!
//! The timers follow Wolfgang Lorenz's description of the chip, in which a
//! signal takes a few cycles to work its way from a register to the counter.

/// What makes a timer count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerInput {
    /// Every clock cycle.
    Clock,
    /// Pulses on a pin that nothing in this machine drives, so it never counts.
    Pin,
    /// Timer B only: each time timer A runs out.
    TimerA,
}

/// One of the chip's two timers. It counts down from `latch` to 0, reports
/// that it ran out, and starts again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    /// The current count.
    pub counter: u16,
    /// The value it starts again from.
    pub latch: u16,
    /// The control register. Bit 0 is start, bit 1 shows the timer on a pin of
    /// port B, bit 2 makes that a square wave, and bit 3 stops it after one
    /// round.
    pub control: u8,
    /// Whether each clock cycle sends a new count signal.
    pub feeding: bool,
    /// Count signals on their way to the counter. The last one arrives next.
    pub counting: [bool; 4],
    /// Requests to reload on their way. The second one arrives next, and the
    /// last one has just arrived: until the next cycle, a new latch value
    /// still goes straight through to the counter.
    pub loading: [bool; 3],
    /// The one-shot setting as of the last cycle, which still counts.
    pub was_one_shot: bool,
    /// The square wave.
    pub toggle: bool,
    /// Whether the timer ran out on the last cycle, which the pulse output
    /// shows.
    pub pulse: bool,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            counter: 0xFFFF,
            latch: 0xFFFF,
            control: 0,
            feeding: false,
            counting: [false; 4],
            loading: [false; 3],
            was_one_shot: false,
            toggle: false,
            pulse: false,
        }
    }
}

impl Timer {
    /// Whether it is running.
    pub fn is_running(&self) -> bool {
        self.control & 0x01 != 0
    }

    fn is_one_shot(&self) -> bool {
        self.control & 0x08 != 0
    }

    /// Send one signal to count, as timer A does to timer B.
    fn count_once(&mut self) {
        self.counting[1] = true;
    }

    /// One clock cycle. Returns whether the timer ran out.
    fn tick(&mut self) -> bool {
        if self.counting[3] {
            self.counter = self.counter.wrapping_sub(1);
        }
        let ran_out = self.counter == 0 && self.counting[2];
        if ran_out {
            if self.is_one_shot() || self.was_one_shot {
                self.control &= !0x01;
                self.feeding = false;
                self.counting[..3].fill(false);
            }
            self.toggle = !self.toggle;
            self.loading[1] = true;
        }
        if self.loading[1] {
            self.counter = self.latch;
            self.counting[2] = false;
        }
        self.pulse = ran_out;
        self.counting = [
            self.feeding,
            self.counting[0],
            self.counting[1],
            self.counting[2],
        ];
        self.loading = [false, self.loading[0], self.loading[1]];
        self.was_one_shot = self.is_one_shot();
        ran_out
    }

    fn set_latch_low(&mut self, value: u8) {
        self.latch = self.latch & 0xFF00 | value as u16;
        if self.loading[2] {
            self.counter = self.latch;
        }
    }

    fn set_latch_high(&mut self, value: u8) {
        self.latch = self.latch & 0x00FF | (value as u16) << 8;
        if self.loading[2] {
            self.counter = self.latch;
        }
        if !self.is_running() {
            self.loading[0] = true;
        }
    }

    fn set_control(&mut self, value: u8, input: TimerInput) {
        let starting = value & 0x01 != 0;
        if starting && !self.is_running() {
            self.toggle = true;
        }
        self.feeding = starting && input == TimerInput::Clock;
        if self.feeding {
            self.counting[..2].fill(true);
        } else {
            self.counting[..2].fill(false);
        }
        if value & 0x10 != 0 {
            self.loading[0] = true;
        }
        self.control = value & !0x10;
    }

    /// What the timer puts on its pin of port B, if it is set to.
    fn output(&self) -> Option<bool> {
        let shows = self.control & 0x02 != 0;
        let square = self.control & 0x04 != 0;
        shows.then_some(if square { self.toggle } else { self.pulse })
    }
}

/// A time of day. Each part holds two decimal digits, one in each half of the
/// byte, so `0x59` is 59.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Time {
    /// Tenths of a second, 0 to 9.
    pub tenths: u8,
    /// Seconds.
    pub seconds: u8,
    /// Minutes.
    pub minutes: u8,
    /// Hours, 1 to 12. The top bit means PM.
    pub hours: u8,
}

impl Time {
    /// One tenth of a second later.
    fn advance(&mut self) {
        /// Add one in decimal. Returns whether it reached `limit` and
        /// started over.
        fn add(part: &mut u8, limit: u8) -> bool {
            // An app may have put any value here, even one with no room to grow.
            let next = part.saturating_add(if *part & 0x0F == 9 { 7 } else { 1 });
            let over = next >= limit;
            *part = if over { 0 } else { next };
            over
        }
        if add(&mut self.tenths, 0x10)
            && add(&mut self.seconds, 0x60)
            && add(&mut self.minutes, 0x60)
        {
            let pm = self.hours & 0x80;
            self.hours = match self.hours & 0x1F {
                0x11 => 0x12 | pm ^ 0x80,
                0x12 => 0x01 | pm,
                0x09 => 0x10 | pm,
                hour => hour.wrapping_add(1) & 0x1F | pm,
            };
        }
    }
}

/// The time-of-day clock. It runs from the mains electricity, which in Europe
/// swings 50 times a second.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    /// The time now.
    pub time: Time,
    /// When to interrupt.
    pub alarm: Time,
    /// The time shown to programs, once they have read the hours and until
    /// they read the tenths. This way it doesn't change while they read it.
    pub frozen: Option<Time>,
    /// Setting the hours stops the clock. Setting the tenths starts it.
    pub stopped: bool,
    /// Mains swings since the last tenth of a second.
    pub swings: u8,
    /// Progress towards the next mains swing.
    pub progress: u32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            time: Time {
                hours: 0x01,
                ..Time::default()
            },
            alarm: Time::default(),
            frozen: None,
            stopped: true,
            swings: 0,
            progress: 0,
        }
    }
}

impl Clock {
    const MAINS_HZ: u32 = 50;

    /// One clock cycle. Returns whether it reached the alarm.
    fn tick(&mut self, expects_50_hz: bool) -> bool {
        self.progress += Self::MAINS_HZ;
        if self.progress < crate::CYCLES_PER_SECOND as u32 {
            return false;
        }
        self.progress -= crate::CYCLES_PER_SECOND as u32;
        if self.stopped {
            return false;
        }
        self.swings += 1;
        if self.swings < if expects_50_hz { 5 } else { 6 } {
            return false;
        }
        self.swings = 0;
        self.time.advance();
        self.time == self.alarm
    }

    fn shown(&self) -> Time {
        self.frozen.unwrap_or(self.time)
    }
}

/// A 6526 chip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cia {
    /// The values to put on port A's output pins.
    pub port_a: u8,
    /// The values to put on port B's output pins.
    pub port_b: u8,
    /// Which of port A's pins are outputs.
    pub direction_a: u8,
    /// Which of port B's pins are outputs.
    pub direction_b: u8,
    /// Timer A.
    pub timer_a: Timer,
    /// Timer B.
    pub timer_b: Timer,
    /// The time-of-day clock.
    pub clock: Clock,
    /// The serial data register. It holds its value but sends nothing.
    pub serial: u8,
    /// What has happened since a program last asked: bit 0 for timer A, bit 1
    /// for timer B, bit 2 for the alarm.
    pub events: u8,
    /// Which of those should interrupt the processor.
    pub enabled: u8,
    /// Interrupts on their way to the processor. The last one arrives next.
    pub interrupt_due: [bool; 2],
    /// Whether the chip is asking for an interrupt.
    pub interrupting: bool,
}

impl Cia {
    const TIMER_A: u8 = 0x01;
    const TIMER_B: u8 = 0x02;
    const ALARM: u8 = 0x04;

    /// What makes timer B count, from its control register.
    pub fn timer_b_input(&self) -> TimerInput {
        match self.timer_b.control >> 5 & 0b11 {
            0b00 => TimerInput::Clock,
            0b01 => TimerInput::Pin,
            _ => TimerInput::TimerA,
        }
    }

    /// Run one clock cycle.
    pub fn tick(&mut self) {
        self.interrupting |= self.interrupt_due[1];
        self.interrupt_due = [false, self.interrupt_due[0]];
        if self.timer_a.tick() {
            if self.timer_b.is_running() && self.timer_b_input() == TimerInput::TimerA {
                self.timer_b.count_once();
            }
            self.report(Self::TIMER_A);
        }
        if self.timer_b.tick() {
            self.report(Self::TIMER_B);
        }
        if self.clock.tick(self.timer_a.control & 0x80 != 0) {
            self.report(Self::ALARM);
        }
    }

    fn report(&mut self, event: u8) {
        self.events |= event;
        self.interrupt_due[1] |= self.enabled & event != 0;
    }

    /// The signals on port A's pins, before anything outside pulls on them.
    /// Inputs float high.
    pub fn pins_a(&self) -> u8 {
        self.port_a | !self.direction_a
    }

    /// The signals on port B's pins, before anything outside pulls on them.
    pub fn pins_b(&self) -> u8 {
        self.timer_pins(self.port_b | !self.direction_b)
    }

    /// Timers that show on port B take over its top two pins.
    pub fn timer_pins(&self, mut pins: u8) -> u8 {
        for (timer, pin) in [(&self.timer_a, 0x40), (&self.timer_b, 0x80)] {
            match timer.output() {
                Some(true) => pins |= pin,
                Some(false) => pins &= !pin,
                None => {}
            }
        }
        pins
    }

    /// Look at a register without changing anything. The two ports depend on
    /// what they are wired to, so pass in what is on their pins.
    pub fn peek(&self, register: u8, pins_a: u8, pins_b: u8) -> u8 {
        let time = self.clock.shown();
        match register & 0x0F {
            0x0 => pins_a,
            0x1 => pins_b,
            0x2 => self.direction_a,
            0x3 => self.direction_b,
            0x4 => self.timer_a.counter as u8,
            0x5 => (self.timer_a.counter >> 8) as u8,
            0x6 => self.timer_b.counter as u8,
            0x7 => (self.timer_b.counter >> 8) as u8,
            0x8 => time.tenths,
            0x9 => time.seconds,
            0xA => time.minutes,
            0xB => time.hours,
            0xC => self.serial,
            0xD => self.events | (self.interrupting as u8) << 7,
            0xE => self.timer_a.control,
            _ => self.timer_b.control,
        }
    }

    /// What a register was last told, as far as the chip keeps that. A timer keeps what it
    /// starts again from, and the interrupt register which events may interrupt. The clock runs on
    /// from what it is told, so it keeps only the alarm, while timer B's control register says that
    /// storing there sets that.
    pub fn stored(&self, register: u8) -> Option<u8> {
        let [a_low, a_high] = self.timer_a.latch.to_le_bytes();
        let [b_low, b_high] = self.timer_b.latch.to_le_bytes();
        let sets_alarm = self.timer_b.control & 0x80 != 0;
        let alarm = &self.clock.alarm;
        Some(match register & 0x0F {
            0x0 => self.port_a,
            0x1 => self.port_b,
            0x2 => self.direction_a,
            0x3 => self.direction_b,
            0x4 => a_low,
            0x5 => a_high,
            0x6 => b_low,
            0x7 => b_high,
            0x8..=0xB if !sets_alarm => return None,
            0x8 => alarm.tenths,
            0x9 => alarm.seconds,
            0xA => alarm.minutes,
            0xB => alarm.hours,
            0xC => self.serial,
            0xD => self.enabled,
            0xE => self.timer_a.control,
            _ => self.timer_b.control,
        })
    }

    /// Read a register as a program does. Reading the interrupt register
    /// clears it.
    pub fn read(&mut self, register: u8, pins_a: u8, pins_b: u8) -> u8 {
        let value = self.peek(register, pins_a, pins_b);
        match register & 0x0F {
            0x8 => self.clock.frozen = None,
            0xB if self.clock.frozen.is_none() => self.clock.frozen = Some(self.clock.time),
            0xD => {
                self.events = 0;
                self.interrupt_due = [false; 2];
                self.interrupting = false;
            }
            _ => {}
        }
        value
    }

    /// Write a register as a program does.
    pub fn write(&mut self, register: u8, value: u8) {
        match register & 0x0F {
            0x0 => self.port_a = value,
            0x1 => self.port_b = value,
            0x2 => self.direction_a = value,
            0x3 => self.direction_b = value,
            0x4 => self.timer_a.set_latch_low(value),
            0x5 => self.timer_a.set_latch_high(value),
            0x6 => self.timer_b.set_latch_low(value),
            0x7 => self.timer_b.set_latch_high(value),
            register @ 0x8..=0xB => self.set_time(register, value),
            0xC => self.serial = value,
            0xD => {
                if value & 0x80 != 0 {
                    self.enabled |= value & 0x1F;
                } else {
                    self.enabled &= !value;
                }
                self.interrupt_due[0] |= !self.interrupting && self.events & self.enabled != 0;
            }
            0xE => {
                let input = match value & 0x20 {
                    0 => TimerInput::Clock,
                    _ => TimerInput::Pin,
                };
                self.timer_a.set_control(value, input);
            }
            _ => {
                let was = self.timer_b.control;
                self.timer_b.control = value;
                let input = self.timer_b_input();
                self.timer_b.control = was;
                self.timer_b.set_control(value, input);
            }
        }
    }

    /// Set the value behind a register and nothing else: no interrupt is
    /// cleared, and no timer starts or reloads. For the interrupt register,
    /// that is which events interrupt the processor.
    pub fn poke(&mut self, register: u8, value: u8) {
        fn low(target: &mut u16, value: u8) {
            *target = *target & 0xFF00 | value as u16;
        }
        fn high(target: &mut u16, value: u8) {
            *target = *target & 0x00FF | (value as u16) << 8;
        }
        match register & 0x0F {
            0x0 => self.port_a = value,
            0x1 => self.port_b = value,
            0x2 => self.direction_a = value,
            0x3 => self.direction_b = value,
            0x4 => low(&mut self.timer_a.counter, value),
            0x5 => high(&mut self.timer_a.counter, value),
            0x6 => low(&mut self.timer_b.counter, value),
            0x7 => high(&mut self.timer_b.counter, value),
            0x8 => self.clock.time.tenths = value,
            0x9 => self.clock.time.seconds = value,
            0xA => self.clock.time.minutes = value,
            0xB => self.clock.time.hours = value,
            0xC => self.serial = value,
            0xD => self.enabled = value & 0x1F,
            0xE => self.timer_a.control = value,
            _ => self.timer_b.control = value,
        }
    }

    /// Set part of the time, or of the alarm if timer B's control register
    /// says so.
    fn set_time(&mut self, register: u8, value: u8) {
        let clock = &mut self.clock;
        let sets_alarm = self.timer_b.control & 0x80 != 0;
        let time = if sets_alarm {
            &mut clock.alarm
        } else {
            &mut clock.time
        };
        match register {
            0x8 => time.tenths = value & 0x0F,
            0x9 => time.seconds = value & 0x7F,
            0xA => time.minutes = value & 0x7F,
            // A quirk of the chip: writing 12 to the clock swaps AM and PM.
            _ if value & 0x1F == 0x12 && !sets_alarm => time.hours = value & 0x9F ^ 0x80,
            _ => time.hours = value & 0x9F,
        }
        if !sets_alarm {
            match register {
                0x8 => clock.stopped = false,
                0xB => {
                    clock.stopped = true;
                    clock.swings = 0;
                }
                _ => {}
            }
        }
    }
}
