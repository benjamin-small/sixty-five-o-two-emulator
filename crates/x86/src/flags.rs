//! The flags: what the last result was like, and how the processor should behave.

const CARRY: u32 = 1 << 31;
const BEFORE_CARRY: u32 = 1 << 30;
const HALF_CARRY: u32 = 1 << 3;

/// The processor's flags.
///
/// Nearly every instruction changes six of them, and hardly any program looks. So an
/// instruction only leaves what they follow from, in the first four fields, and
/// each flag is worked out by a method of its own when someone asks. [`Flags::to_bits`]
/// gives them all, laid out as the processor pushes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Flags {
    /// ZF is set when this is zero.
    pub zero_from: u32,
    /// SF is the top bit of this.
    pub sign_from: u32,
    /// PF is set when the low byte of this has an even number of ones.
    pub parity_from: u32,
    /// What each bit carried into the next one. Bit 31 is CF, the carry out of the top.
    /// OF is set when bits 31 and 30 differ. Bit 3 is AF, the carry out of the low digit.
    pub carries: u32,
    /// The rest, each at its own bit: TF, IF, DF, IOPL, NT, RF and VM.
    pub control: u32,
}

impl Flags {
    /// TF: interrupt after every instruction, which is how debuggers step.
    pub const TRAP: u32 = 1 << 8;
    /// IF: chips may interrupt the program.
    pub const INTERRUPTS: u32 = 1 << 9;
    /// DF: string instructions work downwards.
    pub const DOWN: u32 = 1 << 10;
    /// NT: this task was called by another, and `IRET` goes back to that one.
    pub const NESTED_TASK: u32 = 1 << 14;
    /// RF: a breakpoint at the next instruction is ignored, as it has stopped there before.
    pub const RESUME: u32 = 1 << 16;
    /// VM: in virtual 8086 mode.
    pub const VIRTUAL: u32 = 1 << 17;
    const CONTROL: u32 = 0x0003_7700;

    /// Read the flags from the number that the processor pushes. Bits that aren't flags
    /// are ignored.
    pub fn from_bits(bits: u32) -> Self {
        let bit = |number: u32| bits >> number & 1;
        Self {
            zero_from: 1 - bit(6),
            sign_from: bit(7) << 31,
            parity_from: 1 - bit(2),
            carries: bit(0) << 31 | (bit(0) ^ bit(11)) << 30 | bit(4) << 3,
            control: bits & Self::CONTROL,
        }
    }

    /// All the flags as one number, as the processor pushes them. Bit 1 is always 1.
    pub fn to_bits(self) -> u32 {
        self.control
            | 2
            | self.carry() as u32
            | (self.parity() as u32) << 2
            | (self.half_carry() as u32) << 4
            | (self.zero() as u32) << 6
            | (self.sign() as u32) << 7
            | (self.overflow() as u32) << 11
    }

    /// CF: carry out of an addition, or borrow in a subtraction.
    #[inline(always)]
    pub fn carry(self) -> bool {
        self.carries & CARRY != 0
    }

    /// PF: the result's low byte has an even number of ones.
    #[inline(always)]
    pub fn parity(self) -> bool {
        (self.parity_from as u8).count_ones().is_multiple_of(2)
    }

    /// AF: carry out of the low four bits, for sums in decimal.
    #[inline(always)]
    pub fn half_carry(self) -> bool {
        self.carries & HALF_CARRY != 0
    }

    /// ZF: the result was zero.
    #[inline(always)]
    pub fn zero(self) -> bool {
        self.zero_from == 0
    }

    /// SF: the result's top bit, which is its sign.
    #[inline(always)]
    pub fn sign(self) -> bool {
        (self.sign_from as i32) < 0
    }

    /// OF: the result didn't fit, as a number with a sign.
    #[inline(always)]
    pub fn overflow(self) -> bool {
        (self.carries ^ self.carries << 1) & CARRY != 0
    }

    /// Whether a control flag is set, such as [`Flags::DOWN`].
    #[inline(always)]
    pub fn has(self, control: u32) -> bool {
        self.control & control != 0
    }

    /// IOPL: the outermost ring that may use every port, and hold off interrupts.
    #[inline(always)]
    pub fn io_ring(self) -> u8 {
        (self.control >> 12 & 3) as u8
    }

    /// Set or clear a control flag.
    pub fn set(&mut self, control: u32, on: bool) {
        if on {
            self.control |= control;
        } else {
            self.control &= !control;
        }
    }

    /// Set CF and OF, and leave the others.
    #[inline(always)]
    pub fn set_carry_overflow(&mut self, carry: bool, overflow: bool) {
        self.carries = self.carries & !(CARRY | BEFORE_CARRY)
            | (carry as u32) << 31
            | ((carry ^ overflow) as u32) << 30;
    }

    /// Set CF, and leave the others.
    pub fn set_carry(&mut self, carry: bool) {
        self.set_carry_overflow(carry, self.overflow());
    }

    /// Set AF, and leave the others.
    pub fn set_half_carry(&mut self, half_carry: bool) {
        self.carries = self.carries & !HALF_CARRY | (half_carry as u32) << 3;
    }

    /// Set ZF, and leave the others.
    pub fn set_zero(&mut self, zero: bool) {
        self.zero_from = !zero as u32;
    }

    /// Set ZF, SF and PF from a result of `bits` bits.
    #[inline(always)]
    pub fn set_result(&mut self, result: u32, bits: u32) {
        let at_top = result << (32 - bits);
        self.zero_from = at_top;
        self.sign_from = at_top;
        self.parity_from = result;
    }

    /// Set all six from a result of `bits` bits, and what each of its bits carried.
    #[inline(always)]
    pub fn set_sum(&mut self, result: u32, carried: u32, bits: u32) {
        self.set_result(result, bits);
        self.carries = carried << (32 - bits) | carried & HALF_CARRY;
    }
}

impl Default for Flags {
    /// As after switching on: every flag clear.
    fn default() -> Self {
        Self::from_bits(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_mix_of_flags_round_trips() {
        for bits in 0..=0xFFFF {
            let flags = Flags::from_bits(bits);
            assert_eq!(flags.to_bits(), bits & 0x7FD5 | 2, "{bits:04X}");
        }
    }

    #[test]
    fn a_sum_sets_all_six() {
        // 7F + 01 = 80: the low digit carries, and the sign is wrong.
        let mut flags = Flags::default();
        flags.set_sum(0x80, 0x7F, 8);
        assert_eq!(flags.to_bits(), 0x892);
    }

    #[test]
    fn setting_one_leaves_the_others() {
        for bits in [0x0002, 0x08D7] {
            let mut flags = Flags::from_bits(bits);
            flags.set_carry(bits & 1 == 0);
            assert_eq!(flags.to_bits(), bits ^ 1);
            flags.set_half_carry(bits & 16 == 0);
            assert_eq!(flags.to_bits(), bits ^ 0x11);
            flags.set_zero(bits & 64 == 0);
            assert_eq!(flags.to_bits(), bits ^ 0x51);
        }
    }
}
