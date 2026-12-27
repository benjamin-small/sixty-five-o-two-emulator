//! The processor status flags.

/// The six flags the 6502 stores.
///
/// On the stack the flags travel as one byte laid out `NV1BDIZC`. Bit 5 is
/// always 1, and B is not a stored flag: it only records whether the byte was
/// pushed by an instruction (1) or by a hardware interrupt (0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Flags {
    /// N: bit 7 of the last result.
    pub negative: bool,
    /// V: signed overflow.
    pub overflow: bool,
    /// D: ADC and SBC work in decimal.
    pub decimal: bool,
    /// I: maskable interrupts (IRQ) are ignored.
    pub interrupt_disable: bool,
    /// Z: the last result was zero.
    pub zero: bool,
    /// C: carry out of an addition, or no borrow in a subtraction.
    pub carry: bool,
}

impl Flags {
    /// Read the flags from a status byte. Bits 4 and 5 are not stored, so they
    /// are ignored.
    pub fn from_byte(byte: u8) -> Self {
        Self {
            negative: byte & 0x80 != 0,
            overflow: byte & 0x40 != 0,
            decimal: byte & 0x08 != 0,
            interrupt_disable: byte & 0x04 != 0,
            zero: byte & 0x02 != 0,
            carry: byte & 0x01 != 0,
        }
    }

    /// The status byte with bit 5 set and B clear, as a hardware interrupt
    /// pushes it.
    pub fn to_byte(self) -> u8 {
        0x20 | (self.negative as u8) << 7
            | (self.overflow as u8) << 6
            | (self.decimal as u8) << 3
            | (self.interrupt_disable as u8) << 2
            | (self.zero as u8) << 1
            | self.carry as u8
    }

    /// The status byte with B set, as PHP and BRK push it.
    pub fn to_byte_with_break(self) -> u8 {
        self.to_byte() | 0x10
    }

    /// Set N and Z from a result, as most instructions do.
    pub fn set_nz(&mut self, result: u8) {
        self.negative = result & 0x80 != 0;
        self.zero = result == 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_byte_round_trips_except_the_two_bits_that_are_not_stored() {
        for byte in 0..=255u8 {
            let flags = Flags::from_byte(byte);
            assert_eq!(flags.to_byte(), (byte | 0x20) & !0x10);
            assert_eq!(flags.to_byte_with_break(), byte | 0x30);
        }
    }

    #[test]
    fn set_nz_follows_the_result() {
        let mut flags = Flags::default();
        flags.set_nz(0);
        assert!(flags.zero && !flags.negative);
        flags.set_nz(0x80);
        assert!(!flags.zero && flags.negative);
    }
}
