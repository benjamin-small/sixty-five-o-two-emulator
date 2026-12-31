//! The chip that decides which of the others may interrupt a program.

/// The interrupt controller, an 8259.
///
/// Other chips ask it with a line each: the timer with line 0, and the keyboard with line 1. It
/// passes the most important one on to the processor, which is the one with the lowest number.
/// Then it waits until the program's routine says that it has finished, before it passes on
/// anything that matters as much or less.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interrupts {
    /// The lines that ask and haven't been passed on yet, a bit for each.
    pub asked: u8,
    /// The lines that the program doesn't want to hear.
    pub masked: u8,
    /// The lines whose routines haven't finished.
    pub busy: u8,
    /// The interrupt that line 0 leads to. The others follow. 8, unless a program changes it.
    pub first: u8,
    /// Whether port 20h gives [`busy`](Self::busy) when read, and not [`asked`](Self::asked).
    pub reads_busy: bool,
    /// What a program told a second controller to mask. A PC has one, but nothing here asks it.
    pub second_masked: u8,
    /// How far a program has got with setting the chip up.
    pub setup: Setup,
}

/// The next number that the interrupt controller expects while it is being set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// None: it has been set up.
    Done,
    /// The interrupt for line 0, and whether a last number comes too.
    First(bool),
    /// Where the second controller is, and whether a last number comes too.
    Second(bool),
    /// How it works in detail.
    Last,
}

impl Default for Interrupts {
    fn default() -> Self {
        Self {
            asked: 0,
            masked: 0,
            busy: 0,
            first: 8,
            reads_busy: false,
            second_masked: 0,
            setup: Setup::Done,
        }
    }
}

impl Interrupts {
    /// Have a line ask. Asking again before it was heard changes nothing.
    pub fn ask(&mut self, line: u8) {
        self.asked |= 1 << line;
    }

    /// The line that would be passed on now.
    pub fn ready(&self) -> Option<u8> {
        let wanted = self.asked & !self.masked;
        let line = wanted.trailing_zeros() as u8;
        // The routines that this one may not interrupt.
        let ahead = (2_u16 << line.min(7)).wrapping_sub(1) as u8;
        (wanted != 0 && self.busy & ahead == 0).then_some(line)
    }

    /// Whether a line would be passed on if it asked now.
    pub fn hears(&self, line: u8) -> bool {
        let mut later = self.clone();
        later.asked = 1 << line;
        later.ready().is_some()
    }

    /// Pass the most important line on. Returns the interrupt that the processor should call.
    pub fn take(&mut self) -> Option<u8> {
        let line = self.ready()?;
        self.asked &= !(1 << line);
        self.busy |= 1 << line;
        Some(self.first.wrapping_add(line))
    }

    /// The routine for the most important line has finished, as writing 20h to port 20h says.
    pub fn finish(&mut self) {
        self.busy &= self.busy.wrapping_sub(1);
    }

    /// Read port 20h or 21h.
    pub fn input(&self, port: u16) -> u8 {
        match port {
            0x20 if self.reads_busy => self.busy,
            0x20 => self.asked,
            _ => self.masked,
        }
    }

    /// Write to port 20h or 21h.
    pub fn output(&mut self, port: u16, value: u8) {
        if port == 0x20 {
            match value {
                // Start again. More numbers follow at port 21h.
                _ if value & 0x10 != 0 => {
                    *self = Self {
                        first: self.first,
                        second_masked: self.second_masked,
                        setup: Setup::First(value & 1 != 0),
                        ..Self::default()
                    }
                }
                0x0A => self.reads_busy = false,
                0x0B => self.reads_busy = true,
                // One line by its number, or the most important one.
                0x60..=0x67 => self.busy &= !(1 << (value & 7)),
                0x20 => self.finish(),
                _ => {}
            }
            return;
        }
        self.setup = match self.setup {
            Setup::Done => {
                self.masked = value;
                Setup::Done
            }
            Setup::First(has_last) => {
                self.first = value & 0xF8;
                Setup::Second(has_last)
            }
            Setup::Second(true) => Setup::Last,
            Setup::Second(false) | Setup::Last => Setup::Done,
        };
    }
}
