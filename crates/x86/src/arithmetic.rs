//! Sums, shifts and decimal fixes, and the flags they leave.

use crate::flags::Flags;
use crate::instruction::Size;
use crate::opcode::Mnemonic;

/// `a + b`, and one more if `carry`.
#[inline(always)]
pub fn add(flags: &mut Flags, a: u32, b: u32, carry: bool, size: Size) -> u32 {
    let sum = a.wrapping_add(b).wrapping_add(carry as u32);
    // A bit carries if both have a one there, or if either has and the sum doesn't.
    flags.set_sum(sum, a & b | (a | b) & !sum, size.bits());
    sum & size.mask()
}

/// `a - b`, and one less if `borrow`.
#[inline(always)]
pub fn subtract(flags: &mut Flags, a: u32, b: u32, borrow: bool, size: Size) -> u32 {
    let difference = a.wrapping_sub(b).wrapping_sub(borrow as u32);
    flags.set_sum(difference, !a & b | (!a | b) & difference, size.bits());
    difference & size.mask()
}

/// The flags after AND, OR and XOR. Nothing carries.
#[inline(always)]
pub fn logic(flags: &mut Flags, result: u32, size: Size) -> u32 {
    flags.set_sum(result, 0, size.bits());
    result
}

/// Shift or rotate `value` by `count`, of which the processor only looks at five bits.
pub fn shift(flags: &mut Flags, how: Mnemonic, value: u32, count: u32, size: Size) -> u32 {
    let count = count & 31;
    if count == 0 {
        return value;
    }
    let bits = size.bits();
    let top = |value: u32| value >> (bits - 1) & 1 != 0;
    let below_top = |value: u32| value >> (bits - 2) & 1 != 0;
    let wide = value as u64;
    // Shifting a byte by 16 or 24 leaves the carry that 8 would. Intel doesn't say so, but a
    // real 386 does it.
    let carry_after = if size == Size::Byte && count.is_multiple_of(8) {
        8
    } else {
        count
    };

    let result = match how {
        Mnemonic::RotateLeft => {
            let count = count % bits;
            let result = (wide << count | wide >> (bits - count)) as u32 & size.mask();
            let carry = result & 1 != 0;
            flags.set_carry_overflow(carry, top(result) != carry);
            return result;
        }
        Mnemonic::RotateRight => {
            let count = count % bits;
            let result = (wide >> count | wide << (bits - count)) as u32 & size.mask();
            flags.set_carry_overflow(top(result), top(result) != below_top(result));
            return result;
        }
        // CF is one more bit, above the top one.
        Mnemonic::RotateCarryLeft => {
            let wide = wide | (flags.carry() as u64) << bits;
            let count = count % (bits + 1);
            let turned = wide << count | wide >> (bits + 1 - count);
            let (result, carry) = (turned as u32 & size.mask(), turned >> bits & 1 != 0);
            flags.set_carry_overflow(carry, top(result) != carry);
            return result;
        }
        Mnemonic::RotateCarryRight => {
            let wide = wide | (flags.carry() as u64) << bits;
            let count = count % (bits + 1);
            let turned = wide >> count | wide << (bits + 1 - count);
            let (result, carry) = (turned as u32 & size.mask(), turned >> bits & 1 != 0);
            flags.set_carry_overflow(carry, top(result) != below_top(result));
            return result;
        }
        Mnemonic::ShiftLeft => {
            let result = (wide << count) as u32 & size.mask();
            let carry = wide << carry_after >> bits & 1 != 0;
            flags.set_carry_overflow(carry, top(result) != carry);
            result
        }
        Mnemonic::ShiftRight => {
            let carry = value >> (carry_after - 1) & 1 != 0;
            flags.set_carry_overflow(carry, count == 1 && top(value));
            value >> count
        }
        _ => {
            let signed = size.signed(value);
            flags.set_carry_overflow(signed >> (count - 1) & 1 != 0, false);
            (signed >> count) as u32 & size.mask()
        }
    };
    flags.set_result(result, bits);
    result
}

/// Shift `value`, filling the room with bits from `filler`.
pub fn shift_double(
    flags: &mut Flags,
    left: bool,
    value: u32,
    filler: u32,
    count: u32,
    size: Size,
) -> u32 {
    let count = count & 31;
    if count == 0 {
        return value;
    }
    let bits = size.bits();
    let (v, f) = (value as u64, filler as u64);
    // Three in a row, as 16-bit shifts can go on past the filler and into it again.
    let (result, carry) = if left {
        let row = (v << bits | f) as u128;
        let row = row << bits | f as u128;
        let moved = row << count;
        ((moved >> (2 * bits)) as u32, moved >> (3 * bits) & 1 != 0)
    } else {
        let row = (f << bits | f) as u128;
        let row = row << bits | v as u128;
        ((row >> count) as u32, row >> (count - 1) & 1 != 0)
    };
    let result = result & size.mask();
    let changed = (result ^ value) >> (bits - 1) & 1 != 0;
    flags.set_carry_overflow(carry, changed);
    flags.set_result(result, bits);
    result
}

/// `DAA` and `DAS`: turn a sum of two pairs of digits back into digits.
pub fn decimal(flags: &mut Flags, al: u8, subtracted: bool) -> u8 {
    let low = al & 15 > 9 || flags.half_carry();
    let high = al > 0x99 || flags.carry();
    let fix = if low { 6 } else { 0 } + if high { 0x60 } else { 0 };
    let result = if subtracted {
        al.wrapping_sub(fix)
    } else {
        al.wrapping_add(fix)
    };
    let borrowed = low && if subtracted { al < 6 } else { al > 0xF9 };
    flags.set_result(result as u32, 8);
    flags.set_carry(high || borrowed);
    flags.set_half_carry(low);
    result
}
