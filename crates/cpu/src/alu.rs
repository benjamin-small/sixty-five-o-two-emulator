//! What each instruction computes, apart from when it does it.

use crate::cpu::Cpu;
use crate::opcode::Mnemonic;

/// A few undocumented opcodes mix in a value that depends on the individual
/// chip and its temperature. This is the value the public test suite uses.
const UNSTABLE: u8 = 0xEE;

impl Cpu {
    /// Instructions that touch only registers and flags.
    pub(crate) fn run_implied(&mut self, mnemonic: Mnemonic) {
        use Mnemonic::*;
        match mnemonic {
            ASL | LSR | ROL | ROR => self.a = self.modify(mnemonic, self.a),
            CLC => self.flags.carry = false,
            SEC => self.flags.carry = true,
            CLD => self.flags.decimal = false,
            SED => self.flags.decimal = true,
            CLI => self.flags.interrupt_disable = false,
            SEI => self.flags.interrupt_disable = true,
            CLV => self.flags.overflow = false,
            DEX => self.x = self.with_nz(self.x.wrapping_sub(1)),
            DEY => self.y = self.with_nz(self.y.wrapping_sub(1)),
            INX => self.x = self.with_nz(self.x.wrapping_add(1)),
            INY => self.y = self.with_nz(self.y.wrapping_add(1)),
            TAX => self.x = self.with_nz(self.a),
            TAY => self.y = self.with_nz(self.a),
            TSX => self.x = self.with_nz(self.sp),
            TXA => self.a = self.with_nz(self.x),
            TYA => self.a = self.with_nz(self.y),
            TXS => self.sp = self.x,
            _ => {} // NOP
        }
    }

    /// Instructions that read a value and use it.
    pub(crate) fn run_read(&mut self, mnemonic: Mnemonic, value: u8) {
        use Mnemonic::*;
        match mnemonic {
            LDA => self.a = self.with_nz(value),
            LDX => self.x = self.with_nz(value),
            LDY => self.y = self.with_nz(value),
            AND => self.a = self.with_nz(self.a & value),
            ORA => self.a = self.with_nz(self.a | value),
            EOR => self.a = self.with_nz(self.a ^ value),
            ADC => self.add(value),
            SBC => self.subtract(value),
            CMP => self.compare(self.a, value),
            CPX => self.compare(self.x, value),
            CPY => self.compare(self.y, value),
            BIT => {
                self.flags.zero = self.a & value == 0;
                self.flags.negative = value & 0x80 != 0;
                self.flags.overflow = value & 0x40 != 0;
            }
            LAX => {
                self.a = self.with_nz(value);
                self.x = value;
            }
            LXA => {
                self.a = self.with_nz((self.a | UNSTABLE) & value);
                self.x = self.a;
            }
            ANE => self.a = self.with_nz((self.a | UNSTABLE) & self.x & value),
            LAS => {
                self.a = self.with_nz(value & self.sp);
                self.x = self.a;
                self.sp = self.a;
            }
            ANC => {
                self.a = self.with_nz(self.a & value);
                self.flags.carry = self.flags.negative;
            }
            ALR => self.a = self.modify(LSR, self.a & value),
            ARR => self.and_rotate(value),
            SBX => {
                let both = self.a & self.x;
                self.compare(both, value);
                self.x = both.wrapping_sub(value);
            }
            _ => {} // NOP still reads its operand
        }
    }

    /// Instructions that read a value, change it, and write it back. Returns
    /// the new value.
    pub(crate) fn modify(&mut self, mnemonic: Mnemonic, value: u8) -> u8 {
        use Mnemonic::*;
        let carry_in = self.flags.carry as u8;
        match mnemonic {
            ASL => {
                self.flags.carry = value & 0x80 != 0;
                self.with_nz(value << 1)
            }
            LSR => {
                self.flags.carry = value & 0x01 != 0;
                self.with_nz(value >> 1)
            }
            ROL => {
                self.flags.carry = value & 0x80 != 0;
                self.with_nz(value << 1 | carry_in)
            }
            ROR => {
                self.flags.carry = value & 0x01 != 0;
                self.with_nz(value >> 1 | carry_in << 7)
            }
            INC => self.with_nz(value.wrapping_add(1)),
            DEC => self.with_nz(value.wrapping_sub(1)),
            // The undocumented ones are two documented instructions in one.
            SLO => self.modify_then(ASL, ORA, value),
            RLA => self.modify_then(ROL, AND, value),
            SRE => self.modify_then(LSR, EOR, value),
            RRA => self.modify_then(ROR, ADC, value),
            DCP => self.modify_then(DEC, CMP, value),
            ISC => self.modify_then(INC, SBC, value),
            _ => value,
        }
    }

    fn modify_then(&mut self, first: Mnemonic, second: Mnemonic, value: u8) -> u8 {
        let result = self.modify(first, value);
        self.run_read(second, result);
        result
    }

    /// Whether a branch instruction would branch now.
    pub(crate) fn branch_taken(&self, mnemonic: Mnemonic) -> bool {
        use Mnemonic::*;
        match mnemonic {
            BPL => !self.flags.negative,
            BMI => self.flags.negative,
            BVC => !self.flags.overflow,
            BVS => self.flags.overflow,
            BCC => !self.flags.carry,
            BCS => self.flags.carry,
            BNE => !self.flags.zero,
            BEQ => self.flags.zero,
            _ => false,
        }
    }

    fn with_nz(&mut self, result: u8) -> u8 {
        self.flags.set_nz(result);
        result
    }

    fn compare(&mut self, register: u8, value: u8) {
        self.flags.carry = register >= value;
        self.flags.set_nz(register.wrapping_sub(value));
    }

    fn add(&mut self, value: u8) {
        if self.flags.decimal && self.has_decimal {
            return self.add_decimal(value);
        }
        let sum = self.a as u16 + value as u16 + self.flags.carry as u16;
        let result = sum as u8;
        self.flags.carry = sum > 0xFF;
        // Overflow: both inputs share a sign and the result's sign differs.
        self.flags.overflow = !(self.a ^ value) & (self.a ^ result) & 0x80 != 0;
        self.a = self.with_nz(result);
    }

    /// Each half of a byte holds one decimal digit. On this chip Z follows the
    /// binary sum, while N and V come from the sum before its high digit is
    /// corrected.
    fn add_decimal(&mut self, value: u8) {
        let carry = self.flags.carry as u16;
        let (a, v) = (self.a as u16, value as u16);
        let mut low = (a & 0x0F) + (v & 0x0F) + carry;
        if low >= 0x0A {
            low = ((low + 0x06) & 0x0F) + 0x10;
        }
        let mut sum = (a & 0xF0) + (v & 0xF0) + low;
        self.flags.zero = (a + v + carry) as u8 == 0;
        self.flags.negative = sum & 0x80 != 0;
        self.flags.overflow = !(self.a ^ value) & (self.a ^ sum as u8) & 0x80 != 0;
        if sum >= 0xA0 {
            sum += 0x60;
        }
        self.flags.carry = sum > 0xFF;
        self.a = sum as u8;
    }

    fn subtract(&mut self, value: u8) {
        if !(self.flags.decimal && self.has_decimal) {
            // A - value - borrow is the same as A + NOT value + carry.
            return self.add(!value);
        }
        // Decimal subtraction corrects A, but all flags follow the binary
        // result.
        let borrow = !self.flags.carry as i16;
        let (a, v) = (self.a as i16, value as i16);
        let mut low = (a & 0x0F) - (v & 0x0F) - borrow;
        if low < 0 {
            low = ((low - 0x06) & 0x0F) - 0x10;
        }
        let mut result = (a & 0xF0) - (v & 0xF0) + low;
        if result < 0 {
            result -= 0x60;
        }
        self.flags.decimal = false;
        self.add(!value);
        self.flags.decimal = true;
        self.a = result as u8;
    }

    /// ARR: the chip's adder and rotate circuits interfere, which gives this
    /// opcode its odd flags and a half-working decimal mode.
    fn and_rotate(&mut self, value: u8) {
        let anded = self.a & value;
        let rotated = anded >> 1 | (self.flags.carry as u8) << 7;
        self.flags.set_nz(rotated);
        self.flags.overflow = (rotated ^ rotated << 1) & 0x40 != 0;
        self.a = rotated;
        if !(self.flags.decimal && self.has_decimal) {
            self.flags.carry = rotated & 0x40 != 0;
            return;
        }
        let (low, high) = (anded & 0x0F, anded >> 4);
        if low + (low & 1) > 5 {
            self.a = self.a & 0xF0 | self.a.wrapping_add(6) & 0x0F;
        }
        self.flags.carry = high + (high & 1) > 5;
        if self.flags.carry {
            self.a = self.a.wrapping_add(0x60);
        }
    }
}
